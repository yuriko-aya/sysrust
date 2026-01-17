use sysinfo::{System, Disks};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os_name: String,
    pub kernel_version: String,
    pub os_version: String,
    pub hostname: String,
    pub uptime: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
    pub used_space: u64,
    pub file_system: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CpuInfo {
    pub cpu_count: usize,
    pub global_usage: f32,
    pub per_cpu_usage: Vec<CpuCore>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CpuCore {
    pub name: String,
    pub usage: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_memory: u64,
    pub used_memory: u64,
    pub available_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
}

pub fn get_system_info() -> SystemInfo {
    SystemInfo {
        os_name: System::name().unwrap_or_else(|| "Unknown".to_string()),
        kernel_version: System::kernel_version().unwrap_or_else(|| "Unknown".to_string()),
        os_version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
        hostname: System::host_name().unwrap_or_else(|| "Unknown".to_string()),
        uptime: System::uptime(),
    }
}

pub fn get_disk_info() -> Vec<DiskInfo> {
    let disks = Disks::new_with_refreshed_list();
    
    disks.iter().map(|disk| {
        let total = disk.total_space();
        let available = disk.available_space();
        
        DiskInfo {
            name: disk.name().to_string_lossy().to_string(),
            mount_point: disk.mount_point().to_string_lossy().to_string(),
            total_space: total,
            available_space: available,
            used_space: total - available,
            file_system: disk.file_system().to_string_lossy().to_string(),
        }
    }).collect()
}

pub fn get_cpu_info() -> CpuInfo {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    
    // Give CPU time to collect data
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_cpu_all();
    
    let cpus = sys.cpus();
    let global_usage = sys.global_cpu_usage();
    
    CpuInfo {
        cpu_count: cpus.len(),
        global_usage,
        per_cpu_usage: cpus.iter().map(|cpu| CpuCore {
            name: cpu.name().to_string(),
            usage: cpu.cpu_usage(),
        }).collect(),
    }
}

pub fn get_memory_info() -> MemoryInfo {
    let mut sys = System::new_all();
    sys.refresh_memory();
    
    MemoryInfo {
        total_memory: sys.total_memory(),
        used_memory: sys.used_memory(),
        available_memory: sys.available_memory(),
        total_swap: sys.total_swap(),
        used_swap: sys.used_swap(),
    }
}
