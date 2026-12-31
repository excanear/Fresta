//! Facts about this computer, read from the operating system.

use serde::Serialize;
use sysinfo::{CpuRefreshKind, Disks, Error, MemoryRefreshKind, RefreshKind, System};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub mount: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Computer {
    pub system: Option<String>,
    pub build: Option<String>,
    pub architecture: String,
    pub processor: Option<String>,
    pub threads: usize,
    pub memory_total_bytes: u64,
    pub memory_available_bytes: u64,
    pub disks: Vec<Disk>,
}

/// Memory programs can still use. Cheap, unlike `inspect_computer`.
pub fn available_memory() -> Option<u64> {
    let memory = RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram());
    let system = System::new_with_specifics(memory).ok()?;
    Some(system.available_memory()).filter(|bytes| *bytes > 0)
}

/// Blocking: call it off the interface thread.
pub fn inspect_computer() -> Result<Computer, Error> {
    let system = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::nothing())
            .with_memory(MemoryRefreshKind::nothing().with_ram()),
    )?;
    let mut disks: Vec<Disk> = Disks::new_with_refreshed_list()?
        .iter()
        .filter(|disk| !disk.is_removable() && disk.total_space() > 0)
        .map(|disk| Disk {
            mount: disk.mount_point().display().to_string(),
            free_bytes: disk.available_space(),
            total_bytes: disk.total_space(),
        })
        .collect();
    disks.sort_by(|a, b| a.mount.cmp(&b.mount));
    Ok(Computer {
        system: System::long_os_version().ok(),
        build: System::kernel_version().ok(),
        architecture: System::cpu_arch(),
        processor: system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().trim().to_owned())
            .filter(|name| !name.is_empty()),
        threads: system.cpus().len(),
        memory_total_bytes: system.total_memory(),
        memory_available_bytes: system.available_memory(),
        disks,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_plausible_values() {
        let computer = super::inspect_computer().unwrap();
        assert!(computer.threads > 0);
        assert!(computer.memory_total_bytes > 1 << 30);
        assert!(computer.memory_available_bytes <= computer.memory_total_bytes);
        assert!(!computer.disks.is_empty());
    }
}
