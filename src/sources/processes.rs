use std::{collections::HashMap, time::Instant};

use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

use super::Gpu;

/// `(value, process name)`, unsorted.
pub type Ranking = Vec<(f32, String)>;

/// Per-process CPU %, RAM MB and GPU %. The only place that refreshes processes:
/// owns its `System`, so dropping it frees the process list.
pub struct Processes {
    sys: System,
    gpu: Gpu,
    last_gpu: Option<(Instant, HashMap<String, u64>)>,
}

impl Processes {
    pub fn new(gpu: Gpu) -> Self {
        let sys = System::new().expect("sysinfo init");
        Self {
            sys,
            gpu,
            last_gpu: None,
        }
    }

    /// `[cpu, ram, gpu]`. CPU and GPU are deltas between calls: empty on the first one.
    /// CPU is % of the whole machine like the status item (sysinfo gives % of one core).
    pub fn sample(&mut self) -> [Ranking; 3] {
        self.sys.refresh_cpu_usage(); // core count + global % for `cores()`
        let cores = self.sys.cpus().len() as f32;
        let kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
        self.sys
            .refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        let (now, times) = (Instant::now(), self.gpu.times());
        let procs = self.sys.processes().values();
        let ram = procs
            .clone()
            .map(|p| (p.memory() as f32 / 1_048_576.0, name(p)));
        let (mut cpu, mut gpu) = (vec![], vec![]);
        if let Some((then, old)) = &self.last_gpu {
            let elapsed = (now - *then).as_nanos() as f32;
            gpu = times
                .iter()
                .map(|(who, ns)| {
                    let pct = gpu_pct(old.get(who).copied(), *ns, elapsed);
                    (pct, gpu_name(&self.sys, who))
                })
                .collect();
            cpu = procs.map(|p| (p.cpu_usage() / cores, name(p))).collect();
        }
        let ram = ram.collect();
        self.last_gpu = Some((now, times));
        [cpu, ram, gpu]
    }

    /// `(busy, total)` cores: the global CPU % of the last `sample()`, in cores.
    pub fn cores(&self) -> (f32, usize) {
        let n = self.sys.cpus().len();
        (self.sys.global_cpu_usage() * n as f32 / 100.0, n)
    }

    /// `(used, total)` RAM in GiB, same "used" as the status item's RAM %.
    pub fn ram_gb(&mut self) -> (f32, f32) {
        self.sys.refresh_memory();
        let gb = |b: u64| b as f32 / 1_073_741_824.0;
        (gb(self.sys.used_memory()), gb(self.sys.total_memory()))
    }
}

fn name(p: &Process) -> String {
    p.name().to_string_lossy().into_owned()
}

/// The creator's name is cut at 16 chars: prefer sysinfo's full name for that pid.
fn gpu_name(sys: &System, who: &str) -> String {
    let (pid, short) = parse_creator(who);
    let p = pid.and_then(|pid| sys.process(Pid::from_u32(pid)));
    p.map_or(short.to_owned(), name)
}

/// `IOUserClientCreator`: "pid 414, WindowServer" -> `(Some(414), "WindowServer")`.
/// Any other shape -> `(None, who)`, never panics.
pub fn parse_creator(who: &str) -> (Option<u32>, &str) {
    match who.strip_prefix("pid ").and_then(|w| w.split_once(", ")) {
        Some((pid, name)) => (pid.parse().ok(), name),
        None => (None, who),
    }
}

/// GPU % between two `accumulatedGPUTime` readings (ns) taken `elapsed_ns` apart.
/// No previous reading (new client) or a smaller one (client closed): 0.
pub fn gpu_pct(old: Option<u64>, new: u64, elapsed_ns: f32) -> f32 {
    new.saturating_sub(old.unwrap_or(new)) as f32 * 100.0 / elapsed_ns
}
