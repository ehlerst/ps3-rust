# ps3-rust 🎮

A high-performance, asynchronous Rust CLI and SDK for managing PlayStation 3 consoles running Custom Firmware (CFW) with **webMAN MOD** and **Cobra 8.5**.

---

## Features (With Real Razzle Dazzle ✨)

* 📊 **Live `top` TUI Monitor (`ps3 top`):** Continuous in-place terminal dashboard with real-time ASCII thermal gauges, fan duty bars, uptime clock, and mounted disc telemetry.
* 🔔 **Console Buzzer & Sound Player (`ps3 beep`):** Play hardware beeps and chimes (`single`, `double`, `triple`, `trophy`, `ok`, `error`).
* ❄️ **Dynamic Fan Curve Tuner (`ps3 fan`):** Set manual fan speeds (`ps3 fan 40%`) or configure dynamic auto target temperatures (`ps3 fan --target 65`).
* 💡 **Front LED Indicator Control (`ps3 led`):** Control the front power/LED indicators (`ps3 led green on`, `ps3 led red blink`).
* 📦 **High-Speed Robust FTP Engine:** Sequential batch directory streaming, auto-retry, auto-reconnection, and animated progress bars (speed, ETA, bytes).
* 💬 **On-Screen TV Notifications:** Send instant toast popups to your TV screen over the local network.
* 🔄 **Console Controls:** 1-click clean reboot, power off, library refresh, and 1-click Blu-ray ripping.

---

## Installation & Build

```bash
git clone https://github.com/ehlerst/ps3-rust ~/git/ps3-rust
cd ~/git/ps3-rust
make
make install
```

---

## Usage Guide

### 1. Live Interactive Monitor (Like `top` / `htop`)
```bash
ps3 top
```

Output:
```text
╔═══════════════════════════════════════════════════════════════════════════╗
║                  PLAYSTATION 3 LIVE TELEMETRY (TOP)                       ║
╠═══════════════════════════════════════════════════════════════════════════╣
║ Firmware:     Evilnat 4.93 CEX Cobra 8.5 (Permanent CFW)
║ Network:      192.168.1.100 (WLAN) │ MAC: 00:1A:2B:3C:4D:5E
╟───────────────────────────────────────────────────────────────────────────╢
║ Cell CPU:     [██████████████░░░░░░] 67°C (Peak: 68°C)
║ RSX GPU :     [█████████████░░░░░░░] 64°C
║ Fan Duty:     [██████░░░░░░░░░░░░░░] 30%
║ Storage :     1TB SSHD • 762.6 GB free
║ RAM Usg :     1,756 KB (XMB)
╟───────────────────────────────────────────────────────────────────────────╢
║ Mounted Disc: /dev_hdd0/GAMES/my-homebrew-game.iso
╚═══════════════════════════════════════════════════════════════════════════╝
```

---

### 2. Audio & Hardware Controls
```bash
# Play console chimes
ps3 beep trophy
ps3 beep double
ps3 beep error

# Control Cooling & Fan Curves
ps3 fan 40%           # Set manual 40% fan speed
ps3 fan --target 65   # Maintain target max temp of 65°C
ps3 fan auto          # Enable dynamic auto fan control
ps3 fan syscon        # Reset to stock Sony firmware curves

# Front LED Indicator
ps3 led green on
ps3 led red blink
```

---

### 3. File & Storage Operations
```bash
# List remote files on PS3 storage (rendered as a formatted table)
ps3 ls /dev_hdd0/packages
ps3 ls /dev_hdd0/GAMES

# Upload a single file or an entire directory with batch progress & auto-retry
ps3 put ./my-homebrew-game.pkg /dev_hdd0/packages/
ps3 put ./my-packages-dir/ /dev_hdd0/packages/
ps3 put ./my-homebrew-game.iso /dev_hdd0/PS3ISO/

# Download files or save games from the PS3
ps3 get /dev_hdd0/home/00000001/savedata/ ./local_backup/

# Delete remote files
ps3 rm /dev_hdd0/packages/old_package.pkg
```

---

### 4. Remote Console Control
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

Update default PS3 host:
```bash
ps3 config --set-host 192.168.1.100
```
Or via environment variable:
```bash
export PS3_HOST=192.168.1.100
```
