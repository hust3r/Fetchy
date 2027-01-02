# fetchy

Fast and minimal system fetch tool written in Rust. Built for CachyOS/Arch, works on other Linux distros too. Windows support is experimental.

![Fetchy Screenshot](assets/screenshot.png)

## Features

- OS, kernel, uptime, shell, desktop, terminal and local IP
- CPU, GPU, memory, disk, display and battery
- Package count (pacman, dpkg, rpm, flatpak; installed programs on Windows)
- ASCII logos for many distros and Windows

## Install

The Linux binary and `.deb` need glibc 2.39 or newer. On older systems, build from source.
AUR support soon!

### Arch / CachyOS / Manjaro

```bash
curl -LO [https://github.com/hust3r/Fetchy/releases/latest/download/fetchy-2.5.1-1-x86_64.pkg.tar.zst](https://github.com/hust3r/Fetchy/releases/latest/download/fetchy-2.5.1-1-x86_64.pkg.tar.zst)
sudo pacman -U fetchy-2.5.1-1-x86_64.pkg.tar.zst
```

Or add the pacman repository to `/etc/pacman.conf` (packages are not signed):

```ini
[fetchy]
SigLevel = Optional TrustAll
Server = [https://github.com/hust3r/Fetchy/releases/latest/download](https://github.com/hust3r/Fetchy/releases/latest/download)
```

```bash
sudo pacman -Sy fetchy
```

### Debian / Ubuntu / Linux Mint

```bash
curl -LO [https://github.com/hust3r/Fetchy/releases/latest/download/fetchy_2.5.1_amd64.deb](https://github.com/hust3r/Fetchy/releases/latest/download/fetchy_2.5.1_amd64.deb)
sudo apt install ./fetchy_2.5.1_amd64.deb
```

### Other Linux (standalone binary)

```bash
curl -LO [https://github.com/hust3r/Fetchy/releases/latest/download/fetchy](https://github.com/hust3r/Fetchy/releases/latest/download/fetchy)
sudo install -Dm755 fetchy /usr/local/bin/fetchy
```

### Windows

Download `fetchy-windows-x86_64.exe` from [Releases](https://github.com/hust3r/Fetchy/releases/latest) and run it in a terminal:

```powershell
.\fetchy-windows-x86_64.exe
```

## Build from source

You need [Git](https://git-scm.com/) and [Rust](https://rustup.rs/).

### Linux

On Arch / CachyOS: `sudo pacman -S --needed git rust base-devel`

```bash
git clone [https://github.com/hust3r/Fetchy.git](https://github.com/hust3r/Fetchy.git)
cd Fetchy
cargo build --release
sudo install -Dm755 target/release/fetchy /usr/local/bin/fetchy
```

### Windows

Install Git and Rust (accept the Visual Studio Build Tools when the installer asks), then in PowerShell:

```powershell
git clone [https://github.com/hust3r/Fetchy.git](https://github.com/hust3r/Fetchy.git)
cd Fetchy
cargo build --release
.\target\release\fetchy.exe
```

## Usage

| Option | Description |
| --- | --- |
| `--no-logo` | Hide the logo |
| `--os NAME` | Show the logo of another OS |
| `--support` | List supported OS names |
| `--bench` | Render every logo and measure time |
| `--version` | Show version |
| `--help` | Show help |

## Contributing ASCII Logos

1. Fork the repository.
2. Add your ASCII art in `assets/` (or `src/ascii.rs` once refactored).
3. Open a Pull Request with the distro name and a screenshot.

## Community

- Discord: https://discord.gg/JuX8fQmD7w
- Subreddit: https://reddit.com/r/Fetchy

## License

MIT — see [LICENSE](LICENSE).
