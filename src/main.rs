// SysForge -> Basic Information about your System written in Rust
use std::env; // To get username of the System, sysinfo just exaggerates it
use std::thread;
use sysinfo::{CpuRefreshKind, RefreshKind, MINIMUM_CPU_UPDATE_INTERVAL, System};
// Every cpu information that i would need
fn cpu_info(){
    if let Ok(mut sys) = System::new_with_specifics(
        RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),) {
        // Wait for minimum interval to retrieve the cpu usage
        thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        sys.refresh_cpu_all();
        // Some() built in rust's enum stl -> used by sysinfo as well
        if let Ok(cores) = System::physical_core_count(){
            println!("Cores: {cores}");
        }
        println!("Threads: {}", sys.cpus().len());
        println!("CPU Usage: {:.2}%", sys.global_cpu_usage());
        for cpu in sys.cpus(){
            print!("CPU: {}\n\n", cpu.brand());
            return;
        }
    }
}

fn main() {
    // Sys-Forge
    println!("\n*****SysForge*****\n");
    // Used |_| instead of || as it asks for a argument
    let sys_kernel = System::kernel_version().unwrap_or_else(|_| "Error".to_string());
    let sys_host_name = System::host_name().unwrap_or_else(|_| "Error".to_string());

    // Print Username and HostName of the System
    let sys_user_name = env::var("USER").unwrap_or_else(|_| "Unknown".to_string());
    println!("---{}@{}---",sys_user_name, sys_host_name);
    
    // System::uptime() returns u64 directly -> so used u64
    let sys_uptime: u64 = System::uptime().expect("Error");

    // System_Uptime_Feature Still on work
    let sys_uptime_accurate: String = if sys_uptime > 3600 {
        let hours = sys_uptime as f32 / 3600.0;
        format!("Uptime: {:.2} hours", hours) // to print 2 digit after .
    } else {
        let minutes = sys_uptime as f32 / 60.0;
        format!("Uptime: {:.2} minutes", minutes)
    };

    /* To get Dynamic Metrics that is Ram, CPU, Processes usage
        */
    // if let Ok() is a function that checks if the returned result inside
    // () is Ok or no. It is pretty useful, mut sys just creates a mutable version of everything inside the new_all struct of System
    if let Ok(mut sys) = System::new_all() {
        // Update all information of the sys struct -> acc to rust docs
        sys.refresh_all();
        // 1gb -> 1024*1024*1024 bytes (fortunately, this lib gives us memory in bytes instead of bits)
        let used_mem: f32 = sys.used_memory() as f32 / (1024.0*1024.0*1024.0);
        let total_mem: f32 = sys.total_memory() as f32 / (1024.0*1024.0*1024.0);
        println!("Memory: {:.2} GIB / {:.2} GIB", used_mem, total_mem);
        
    }
    println!("HostName: {}\nKernel: {}\n{}", sys_host_name, sys_kernel, sys_uptime_accurate);
    cpu_info(); 
}
