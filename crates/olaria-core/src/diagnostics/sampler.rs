//! Memory and CPU of a process, without any tool.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod proc;

#[cfg(target_os = "macos")]
pub use macos::Sampler;
#[cfg(not(target_os = "macos"))]
pub use proc::Sampler;

/// What the process was using at some moment.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sample {
    /// Resident memory, in bytes.
    pub memory: u64,
    /// Percentage of all the processors, since the previous sample.
    pub cpu: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_uses_memory() {
        let sample = Sampler::new(std::process::id().into()).sample().unwrap();
        assert!(sample.memory > 1024 * 1024);
    }
}
