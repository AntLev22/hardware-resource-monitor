use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

#[derive(Clone)]
pub struct Snapshot {
    pub cpu_percent: f64,     // 0..100
    pub mem_percent: f64,     // 0..100
    pub total_mem_mb: u64,
    pub used_mem_mb: u64,
    pub per_core: Vec<f64>,   // per-core CPU usage 0..100
}

pub struct Metrics {
    sys: System,
}

impl Metrics {
    pub fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::new()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        Self { sys }
    }

    pub fn sample(&mut self) -> Snapshot {
        self.sys.refresh_specifics(
            RefreshKind::new()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );

        let cpu = self.sys.global_cpu_info().cpu_usage() as f64;

        let total = self.sys.total_memory();
        let avail = self.sys.available_memory();
        let used = total.saturating_sub(avail);
        let mem_percent = if total > 0 {
            used as f64 * 100.0 / total as f64
        } else {
            0.0
        };

        let per_core = self
            .sys
            .cpus()
            .iter()
            .map(|c| c.cpu_usage() as f64)
            .collect::<Vec<_>>();

        Snapshot {
            cpu_percent: cpu,
            mem_percent,
            total_mem_mb: (total / 1024) as u64,
            used_mem_mb: (used / 1024) as u64,
            per_core,
        }
    }
}