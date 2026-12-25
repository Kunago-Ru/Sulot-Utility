# ⚡ sulot

Lightweight, instant network runner & installer for Linux written in Rust. Built for **AerOS**, works on any Debian/Ubuntu-based distro.

## ✨ Features
- **GitHub Releases Auto-Resolver:** Pass any repository URL, and `sulot` automatically finds and downloads the latest `x86_64` `.AppImage`, `.deb`, or Linux binary.
- **Zero-Friction Execution:** Automatically sets executable permissions (`chmod +x`), creates a `.desktop` shortcut for Wayland launchers (`fuzzel`, `rofi`, `wofi`), and launches the app immediately.
- **Native `.deb` Support:** Automatically installs `.deb` packages via `apt` and cleans up temporary files.

## 🛠️ Build from source

```bash
cargo build --release
sudo cp target/release/sulot /usr/local/bin/sulot
```
