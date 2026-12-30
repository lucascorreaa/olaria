//! Memory and CPU from the system calls of macOS.

use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};

use super::Sample;

pub struct Sampler {
    /// Kept between samples: the CPU usage is the difference from the previous one.
    system: Option<System>,
    process: Option<Pid>,
    processors: f64,
}

impl Sampler {
    pub fn new(process: i64) -> Self {
        let processors = std::thread::available_parallelism().map_or(1, usize::from);
        Self {
            system: System::new().ok(),
            process: u32::try_from(process).ok().map(Pid::from_u32),
            processors: processors as f64,
        }
    }

    /// `None` when the process is gone.
    pub fn sample(&mut self) -> Option<Sample> {
        let (system, id) = (self.system.as_mut()?, self.process?);
        let details = ProcessRefreshKind::nothing().with_cpu().with_memory().without_tasks();
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[id]), true, details);
        let process = system.process(id)?;
        let cpu = f64::from(process.cpu_usage()) / self.processors;
        (process.status() != ProcessStatus::Zombie)
            .then(|| Sample { memory: process.memory(), cpu: cpu.min(100.) })
    }
}
