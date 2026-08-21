use crate::client::Ps3Client;
use anyhow::Result;
use colored::*;
use std::time::Duration;
use tokio::time::sleep;

pub async fn run_monitor(client: &Ps3Client, interval_secs: u64) -> Result<()> {
    println!("{}", "Starting PlayStation 3 Live Monitor (Press Ctrl+C to exit)...".cyan());
    
    loop {
        match client.get_status().await {
            Ok(status) => {
                // Clear screen and move cursor to top-left
                print!("\x1B[2J\x1B[1;1H");

                let cpu_bar = render_gauge(status.cpu_temp, 90, 20);
                let rsx_bar = render_gauge(status.rsx_temp, 90, 20);
                let fan_bar = render_gauge(status.fan_percent, 100, 20);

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
                println!("{}", "║                  PLAYSTATION 3 LIVE TELEMETRY (TOP)                       ║".cyan().bold());
                println!("{}", "╠═══════════════════════════════════════════════════════════════════════════╣".cyan().bold());
                println!("{} {}:     {} (Permanent CFW)", "║".cyan().bold(), "Firmware".bold(), format!("Evilnat {}", status.firmware).green());
                println!("{} {}:      {} ({}) │ MAC: {}", "║".cyan().bold(), "Network".bold(), status.ip_address.white(), status.network_type.white(), status.mac_address.white());
                
                if let (Some(sess), Some(life)) = (&status.uptime_session, &status.uptime_lifetime) {
                    let cycles = status.power_cycles.as_deref().unwrap_or("N/A");
                    println!("{} {}:       Session: {} │ Lifetime: {} ({})", "║".cyan().bold(), "Uptime".bold(), sess.white(), life.white(), cycles.white());
                }

                println!("{}", "╟───────────────────────────────────────────────────────────────────────────╢".cyan().bold());
                println!("{} {}:     {} {} (Peak: {}°C)", "║".cyan().bold(), "Cell CPU".bold(), cpu_bar, cpu_color, status.cpu_max.unwrap_or(status.cpu_temp));
                println!("{} {}:     {} {}", "║".cyan().bold(), "RSX GPU ".bold(), rsx_bar, rsx_color);
                println!("{} {}:     {} {}", "║".cyan().bold(), "Fan Duty".bold(), fan_bar, status.fan_speed.yellow().bold());
                println!("{} {}:      1TB SSHD • {}", "║".cyan().bold(), "Storage ".bold(), status.hdd_free.green().bold());
                
                if let Some(mem) = &status.mem_usage {
                    println!("{} {}:    {}", "║".cyan().bold(), "RAM Usg ".bold(), mem.white());
                }

                println!("{}", "╟───────────────────────────────────────────────────────────────────────────╢".cyan().bold());
                if let Some(disc) = &status.mounted_disc {
                    println!("{} {}: {}", "║".cyan().bold(), "Mounted Disc".bold(), disc.bright_blue().bold());
                } else {
                    println!("{} {}: {}", "║".cyan().bold(), "Mounted Disc".bold(), "None (No virtual disc mounted)".yellow());
                }
                println!("{}", "╚═══════════════════════════════════════════════════════════════════════════╝".cyan().bold());
                println!("{}", "  [Ctrl+C] Exit Live Monitor".dimmed());
            }
            Err(e) => {
                println!("{}: {}", "Connection lost, retrying...".yellow(), e);
            }
        }

        sleep(Duration::from_secs(interval_secs)).await;
    }
}

fn render_gauge(value: u32, max: u32, width: usize) -> ColoredString {
    let ratio = (value as f32 / max as f32).clamp(0.0, 1.0);
    let filled = (ratio * width as f32).round() as usize;
    let empty = width.saturating_sub(filled);

    let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(empty));
    if ratio < 0.75 {
        bar.green()
    } else if ratio < 0.88 {
        bar.yellow()
    } else {
        bar.red()
    }
}
