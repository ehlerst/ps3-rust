mod client;
mod config;
mod dashboard;
mod ftp;

use anyhow::Result;
use clap::{Parser, Subcommand};
use client::Ps3Client;
use config::Config;
use ftp::Ps3Ftp;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "ps3",
    version = "0.1.0",
    author = "Tim Ehlers",
    about = "A high-performance Rust CLI tool for PlayStation 3 homebrew management (webMAN MOD, FTP, Homebrew, Telemetry)"
)]
struct Cli {
    #[arg(short = 'H', long, help = "Override PS3 IP address / Hostname")]
    host: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Display formatted real-time system dashboard (Thermals, Fan, Storage, Uptime)")]
    Status,

    #[command(about = "List remote files on PS3 storage")]
    Ls {
        #[arg(default_value = "/dev_hdd0/packages", help = "Remote directory path")]
        path: String,
    },

    #[command(about = "Upload local file to PS3 storage with progress bar")]
    Put {
        #[arg(help = "Local file path")]
        local_path: PathBuf,

        #[arg(default_value = "/dev_hdd0/packages", help = "Remote destination path")]
        remote_path: String,
    },

    #[command(about = "Download remote file from PS3 storage with progress bar")]
    Get {
        #[arg(help = "Remote file path")]
        remote_path: String,

        #[arg(default_value = ".", help = "Local destination path")]
        local_path: PathBuf,
    },

    #[command(about = "Delete a remote file from PS3 storage")]
    Rm {
        #[arg(help = "Remote file path to delete")]
        remote_path: String,
    },

    #[command(about = "Send an on-screen toast / popup notification to the PS3 TV screen")]
    Popup {
        #[arg(help = "Message content to display")]
        message: String,
    },

    #[command(about = "Mount a game ISO or folder on the PS3")]
    Mount {
        #[arg(help = "Path to the game file (e.g. /dev_hdd0/GAMES/my-homebrew-game.iso)")]
        path: String,
    },

    #[command(about = "Unmount / Eject the currently active virtual disc")]
    Unmount,

    #[command(about = "Trigger webMAN MOD to rescan games and refresh the XMB menu")]
    Refresh,

    #[command(about = "Perform a clean software reboot of the PS3 console")]
    Reboot,

    #[command(about = "Cleanly power off the PS3 console")]
    Shutdown,

    #[command(about = "Trigger a background 1-click rip of the inserted Blu-ray disc")]
    RipDisc,

    #[command(about = "Show or update configuration")]
    Config {
        #[arg(long, help = "Set default PS3 IP address")]
        set_host: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut cfg = Config::load()?;

    if let Some(h) = cli.host {
        cfg.host = h;
    }

    let client = Ps3Client::new(&cfg.host, cfg.http_port, cfg.timeout_secs);

    match cli.command.unwrap_or(Commands::Status) {
        Commands::Status => {
            let status = client.get_status().await?;
            dashboard::print_dashboard(&status);
        }
        Commands::Ls { path } => {
            let mut ftp = Ps3Ftp::connect(&cfg.host, cfg.ftp_port, &cfg.user, &cfg.pass)?;
            ftp.list(&path)?;
        }
        Commands::Put {
            local_path,
            remote_path,
        } => {
            let mut ftp = Ps3Ftp::connect(&cfg.host, cfg.ftp_port, &cfg.user, &cfg.pass)?;
            ftp.upload(&local_path, &remote_path)?;
        }
        Commands::Get {
            remote_path,
            local_path,
        } => {
            let mut ftp = Ps3Ftp::connect(&cfg.host, cfg.ftp_port, &cfg.user, &cfg.pass)?;
            ftp.download(&remote_path, &local_path)?;
        }
        Commands::Rm { remote_path } => {
            let mut ftp = Ps3Ftp::connect(&cfg.host, cfg.ftp_port, &cfg.user, &cfg.pass)?;
            ftp.delete(&remote_path)?;
        }
        Commands::Popup { message } => {
            client.popup(&message).await?;
            println!("Popup sent to PS3 screen: \"{}\"", message);
        }
        Commands::Mount { path } => {
            client.mount(&path).await?;
            println!("Mounted {} on PS3!", path);
        }
        Commands::Unmount => {
            client.unmount().await?;
            println!("Unmounted virtual disc!");
        }
        Commands::Refresh => {
            client.refresh().await?;
            println!("PS3 game library refreshed!");
        }
        Commands::Reboot => {
            client.restart().await?;
            println!("Clean reboot signal sent to PS3!");
        }
        Commands::Shutdown => {
            client.shutdown().await?;
            println!("Shutdown signal sent to PS3!");
        }
        Commands::RipDisc => {
            client.rip_disc().await?;
            println!("Blu-ray disc ripping started in background on PS3!");
        }
        Commands::Config { set_host } => {
            if let Some(new_host) = set_host {
                cfg.host = new_host;
                cfg.save()?;
                println!("Default host updated to: {}", cfg.host);
            } else {
                println!("Current Config File: {:?}", Config::config_path());
                println!("  Host:         {}", cfg.host);
                println!("  HTTP Port:    {}", cfg.http_port);
                println!("  FTP Port:     {}", cfg.ftp_port);
                println!("  Timeout:      {}s", cfg.timeout_secs);
            }
        }
    }

    Ok(())
}
