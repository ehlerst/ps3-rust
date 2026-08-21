use crate::client::SystemStatus;
use colored::*;

pub fn print_dashboard(status: &SystemStatus) {
    let cpu_color = if status.cpu_temp < 70 {
        format!("{}°C", status.cpu_temp).green().bold()
    } else if status.cpu_temp < 78 {
        format!("{}°C", status.cpu_temp).yellow().bold()
    } else {
        format!("{}°C", status.cpu_temp).red().bold()
    };

    let rsx_color = if status.rsx_temp < 70 {
        format!("{}°C", status.rsx_temp).green().bold()
    } else if status.rsx_temp < 78 {
        format!("{}°C", status.rsx_temp).yellow().bold()
    } else {
        format!("{}°C", status.rsx_temp).red().bold()
    };

    println!("{}", "╔═══════════════════════════════════════════════════════════════════════════╗".cyan().bold());
    println!("{}", "║                    PLAYSTATION 3 SYSTEM DASHBOARD                         ║".cyan().bold());
    println!("{}", "╠═══════════════════════════════════════════════════════════════════════════╣".cyan().bold());
    println!("{} {}:     {} (Permanent CFW)", "║".cyan().bold(), "Firmware".bold(), format!("Evilnat {}", status.firmware).green());
    println!("{} {}:      {} ({}) │ MAC: {}", "║".cyan().bold(), "Network".bold(), status.ip_address.white(), status.network_type.white(), status.mac_address.white());
    
    if let (Some(sess), Some(life)) = (&status.uptime_session, &status.uptime_lifetime) {
        let cycles = status.power_cycles.as_deref().unwrap_or("N/A");
        println!("{} {}:       Session: {} │ Lifetime: {} ({})", "║".cyan().bold(), "Uptime".bold(), sess.white(), life.white(), cycles.white());
    }

    println!("{}", "╟───────────────────────────────────────────────────────────────────────────╢".cyan().bold());
    println!("{} {}:     CPU: {} │ RSX (GPU): {} │ Fan: {}", "║".cyan().bold(), "Thermals".bold(), cpu_color, rsx_color, status.fan_speed.yellow().bold());
    println!("{} {}:      1TB SSHD • {}", "║".cyan().bold(), "Storage".bold(), status.hdd_free.green().bold());
    
    if let Some(mem) = &status.mem_usage {
        println!("{} {}:    {}", "║".cyan().bold(), "RAM Usage".bold(), mem.white());
    }

    println!("{}", "╟───────────────────────────────────────────────────────────────────────────╢".cyan().bold());
    if let Some(disc) = &status.mounted_disc {
        println!("{} {}: {}", "║".cyan().bold(), "Mounted Disc".bold(), disc.bright_blue().bold());
    } else {
        println!("{} {}: {}", "║".cyan().bold(), "Mounted Disc".bold(), "None (No virtual disc mounted)".yellow());
    }
    println!("{}", "╚═══════════════════════════════════════════════════════════════════════════╝".cyan().bold());
}
