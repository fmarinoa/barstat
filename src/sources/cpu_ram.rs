use sysinfo::System;

/// Global CPU % and used RAM %, from mach host stats. Never refreshes processes.
pub struct CpuRam(System);

impl CpuRam {
    pub fn new() -> Self {
        let mut sys = System::new().expect("sysinfo init");
        sys.refresh_cpu_usage(); // baseline: the first sample, 2 s later, gets a real delta
        Self(sys)
    }

    /// `(cpu %, ram %)`. RAM matches Activity Monitor's "Memory Used".
    pub fn sample(&mut self) -> (f32, f32) {
        let sys = &mut self.0;
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let ram = sys.used_memory() as f32 * 100.0 / sys.total_memory() as f32;
        (sys.global_cpu_usage(), ram)
    }
}
