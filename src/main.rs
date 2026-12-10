use sysinfo::System;

fn main() {
    // System::uptime() returns u64 directly -> so used u64
    let sys_uptime: u64 = System::uptime().expect("Error");

    // System_Uptime_Feature Still on work
    let sys_uptime_accurate: String = if sys_uptime > 3600 {
        let hours = sys_uptime as f32 / 3600.0;
        format!("{:.2} hours", hours) // to print 2 digit after .
    } else {
        let minutes = sys_uptime as f32 / 60.0;
        format!("{:.2} minutes", minutes)
    };

    // Used |_| instead of || as it asks for a argument
    let sys_kernel = System::kernel_version().unwrap_or_else(|_| "Error".to_string());
    let sys_host_name = System::host_name().unwrap_or_else(|_| "Error".to_string());

    println!("{}\n{}\n{}", sys_host_name, sys_kernel, sys_uptime_accurate);
}
