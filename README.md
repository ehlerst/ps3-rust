# ps3-rust 🎮

A high-performance, asynchronous Rust CLI and SDK for managing PlayStation 3 consoles running Custom Firmware (CFW) with **webMAN MOD** and **Cobra 8.5**.

---

## Features

* 🚀 **Real-Time Telemetry Dashboard:** Live CPU/RSX thermal sensors, fan speed, memory usage, lifetime power cycles, and mounted homebrew game status with ANSI color thresholds.
* 📦 **High-Speed Multi-Threaded FTP:** List directories, upload PKGs with animated progress bars (speed, ETA, bytes), download saves, and delete files.
* 🎮 **Remote Homebrew & Disc Management:** Mount, unmount, and manage homebrew games remotely.
* 💬 **On-Screen TV Notifications:** Send instant toast popups to your TV screen over the local network.
* 🔄 **Console Controls:** 1-click clean reboot, power off, and library refresh.

---

## Installation & Build

```bash
git clone https://github.com/ehlerst/ps3-rust ~/git/ps3-rust
cd ~/git/ps3-rust
cargo build --release
cp target/release/ps3 ~/.local/bin/ps3
```

---

## Usage

### 1. Real-Time System Dashboard
```bash
ps3 status
```

Output:
```text
╔═══════════════════════════════════════════════════════════════════════════╗
║                    PLAYSTATION 3 SYSTEM DASHBOARD                         ║
╠═══════════════════════════════════════════════════════════════════════════╣
║ Firmware:     Evilnat 4.93 CEX Cobra 8.5 (Permanent CFW)
║ Network:      192.168.1.100 (WLAN) │ MAC: 00:1A:2B:3C:4D:5E
╟───────────────────────────────────────────────────────────────────────────╢
║ Thermals:     CPU: 67°C │ RSX (GPU): 64°C │ Fan: 30%
║ Storage:      1TB SSHD • 762.6 GB free
║ RAM Usage:    1,756 KB (XMB)
╟───────────────────────────────────────────────────────────────────────────╢
║ Mounted Disc: /dev_hdd0/GAMES/my-homebrew-game.iso
╚═══════════════════════════════════════════════════════════════════════════╝
```

---

### 2. File & Storage Operations
```bash
# List remote files on PS3 storage (rendered as a formatted table)
ps3 ls /dev_hdd0/packages
ps3 ls /dev_hdd0/GAMES

# Upload a homebrew game or package with live progress bar
ps3 put ./my-homebrew-game.pkg /dev_hdd0/packages/
ps3 put ./my-homebrew-game.iso /dev_hdd0/GAMES/

# Download files or save games from the PS3
ps3 get /dev_hdd0/home/00000001/savedata/ ./local_backup/

# Delete remote files
ps3 rm /dev_hdd0/packages/old_package.pkg
```

---

### 3. Remote Console Control
```bash
# Send an on-screen toast popup to your TV
ps3 popup "Homebrew transfer complete!"

# Mount a homebrew game
ps3 mount /dev_hdd0/GAMES/my-homebrew-game.iso

# Unmount active virtual disc
ps3 unmount

# Trigger Blu-ray disc ripping to HDD
ps3 rip-disc

# Refresh XMB Game Library
ps3 refresh

# Clean Reboot or Shutdown
ps3 reboot
ps3 shutdown
```

---

## Configuration

Configuration is automatically stored in `~/.config/ps3/config.toml`:

```toml
host = "192.168.1.100"
ftp_port = 21
http_port = 80
user = "anonymous"
pass = ""
timeout_secs = 15
```

You can update the default PS3 IP address anytime with:
```bash
ps3 config --set-host 192.168.1.100
```
Or set the environment variable:
```bash
export PS3_HOST=192.168.1.100
```
