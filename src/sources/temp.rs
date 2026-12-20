use sysinfo::Components;

/// Hottest CPU die sensor, °C. `None` without `tdie` sensors (Intel).
pub struct Temp(Option<Components>);

impl Temp {
    pub fn new() -> Self {
        Self(Components::new_with_refreshed_list().ok())
    }

    pub fn sample(&mut self) -> Option<f32> {
        // CPU die sensors only; tdev/tcal are bogus or constants on Apple Silicon.
        self.0
            .iter_mut()
            .flat_map(|c| c.iter_mut())
            .filter(|c| c.label().contains("tdie"))
            .filter_map(|c| {
                c.refresh();
                c.temperature()
            })
            .reduce(f32::max)
    }
}
