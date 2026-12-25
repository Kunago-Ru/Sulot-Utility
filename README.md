# ⚡ sulot

Lightweight, instant network runner & installer for Linux written in Rust. Built for **AerOS**, works on any Debian/Ubuntu-based distro.

## ✨ Features
- **GitHub Releases Auto-Resolver:** Pass any repository URL, and `sulot` automatically finds and downloads the latest `x86_64` `.AppImage`, `.deb`, or Linux binary.
- **Zero-Friction Execution:** Automatically sets executable permissions (`chmod +x`), creates a `.desktop` shortcut for Wayland launchers (`fuzzel`, `rofi`, `wofi`), and launches the app immediately.
- **Native `.deb` Support:** Automatically installs `.deb` packages via `apt` and cleans up temporary files.

## 📥 Quick Install (Pre-built Binary)

```bash
sudo curl -fL "https://github.com/Kunago-Ru/Sulot-Utility/releases/download/v1.0.1/sulot_v1.0.0" -o /usr/local/bin/sulot && sudo chmod +x /usr/local/bin/sulot
```

## 🛠️ Build from Source

```bash
git clone "https://github.com/Kunago-Ru/Sulot-Utility" /tmp/sulot && cd /tmp/sulot && cargo build --release && sudo cp target/release/sulot /usr/local/bin/sulot && rm -rf /tmp/sulot
```

## 🚀 Usage

```bash
# Install & run the latest release from a GitHub repository
sulot <github-repo-url>

# Or download and run any direct AppImage / binary URL
sulot <direct-file-url>
```
