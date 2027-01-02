use std::collections::HashSet;
use std::env;
use std::fs;
use std::net::UdpSocket;
use std::path::Path;
use std::time::Instant;

const VERSION: &str = "2.5.1";
const R: &str = "\x1b[0m";
const B: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

const SUPPORTED_OS: &[&str] = &[
    "cachyos", "arch", "endeavouros", "manjaro", "ubuntu", "mint", "pop",
    "debian", "kali", "fedora", "opensuse", "alpine", "gentoo", "void", "nixos", "linux",
    "mx", "zorin", "windows",
];

fn logo(id: &str) -> Option<(&'static str, &'static [&'static str])> {
    match id {
        "cachyos" => Some(("\x1b[38;5;48m", &["    ______    ", "  /  _____/   ", " /  /   __    ", " /  /  /_/    ", " \\  \\_____    ", "  \\_______/   "])),
        "arch" => Some(("\x1b[38;5;51m", &["       /\\       ", "      /  \\      ", "     /\\   \\     ", "    /      \\    ", "   /   ,,   \\   ", "  /   |  |   \\  ", " /_-''    ''-_\\ "])),
        "endeavouros" => Some(("\x1b[38;5;135m", &["     /''''.     ", "   .'  __  '.   ", " .'  .'  '-. \\  ", " '...........'  "])),
        "manjaro" => Some(("\x1b[38;5;41m", &["  +----+  +--+  ", "  |    |  |  |  ", "  |  +-+  |  |  ", "  |  | |  |  |  ", "  +--+ +--+--+  "])),
        "ubuntu" => Some(("\x1b[38;5;208m", &["     .----.     ", "   .' (o)  '.   ", "  | (o)  (o) |  ", "   '.  (o) .'   ", "     '----'     "])),
        "mint" | "linuxmint" => Some(("\x1b[38;5;77m", &["  +----------+  ", "  |  _    _  |  ", "  | | |__| | |  ", "  | |_|  |_| |  ", "  +----------+  "])),
        "pop" => Some(("\x1b[38;5;45m", &["  +--------+    ", "  | +--+   |    ", "  | +--+ +-+    ", "  | |           ", "  +-+           "])),
        "debian" => Some(("\x1b[38;5;197m", &["     .----.     ", "   .' .--. '.   ", "  |  | ( )   |  ", "   \\  '--'      ", "    '._         "])),
        "kali" => Some(("\x1b[38;5;33m", &["     .----.     ", "    / .-.  \\    ", "   / /   \\  \\   ", "  / /     \\  \\  ", "  '--'     '--' "])),
        "fedora" => Some(("\x1b[38;5;39m", &["    .------.    ", "  .'  ____/     ", " |   |___/      ", " |   |          ", "  \\  |          "])),
        "opensuse" => Some(("\x1b[38;5;118m", &["   .--------.   ", "  |  .----.  |  ", "  | | (oo) | |  ", "   \\ '--'  /   ", "    '------'    "])),
        "alpine" => Some(("\x1b[38;5;68m", &["     /''\\       ", "    /   \\  /\\   ", "   /____\\/____\\"])),
        "gentoo" => Some(("\x1b[38;5;141m", &["    .------.    ", "  .' .----. '.  ", "   \\  '----'  /   ", "     '------'   "])),
        "void" => Some(("\x1b[38;5;71m", &["    .------.    ", "  .' .----. '.  ", "  | | ____ | |  ", "   \\ '------' /   "])),
        "nixos" => Some(("\x1b[38;5;111m", &["   \\   |   /    ", "  -----+-----   ", "      /  |  \\   "])),
        "mx" => Some(("\x1b[38;5;250m", &["  \\\\  //  ", "   \\\\//   ", "   //\\\\   ", "  //  \\\\  "])),
        "zorin" => Some(("\x1b[38;5;39m", &["   ______   ", "  /_____/   ", "  ______    ", " /_____/    "])),
        "windows" => Some(("\x1b[38;5;39m", &["  #### ####  ", "  #### ####  ", "             ", "  #### ####  ", "  #### ####  "])),
        "linux" => Some(("\x1b[38;5;244m", &["     .----.     ", "    / ..   \\    ", "   |  |__|  |   ", "   .' '--' '.   ", "  (__________)  "])),
        _ => None,
    }
}

fn vis_len(s: &str) -> usize {
    let (mut n, mut esc) = (0usize, false);
    for c in s.chars() {
        if c == '\x1b' { esc = true; }
        else if esc { if c == 'm' { esc = false; } }
        else { n += 1; }
    }
    n
}

fn os_release() -> (String, String, Vec<String>) {
    let (mut id, mut pretty, mut like) = (String::new(), String::new(), Vec::new());
    if let Ok(s) = fs::read_to_string("/etc/os-release") {
        for l in s.lines() {
            if let Some(v) = l.strip_prefix("ID=") { id = v.trim_matches('"').to_lowercase(); }
            else if let Some(v) = l.strip_prefix("PRETTY_NAME=") { pretty = v.trim_matches('"').to_string(); }
            else if let Some(v) = l.strip_prefix("ID_LIKE=") { like = v.trim_matches('"').split_whitespace().map(str::to_lowercase).collect(); }
        }
    }
    if Path::new("/etc/mx-version").exists() { id = "mx".into(); }
    if pretty.is_empty() { pretty = if id.is_empty() { "Linux".into() } else { id.clone() }; }
    (id, pretty, like)
}

fn cpu() -> String {
    fs::read_to_string("/proc/cpuinfo").ok().and_then(|s| {
        s.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split_once(':')).map(|(_, v)| {
            v.trim().split(" w/").next().unwrap_or(v).replace("(R)", "").replace("(TM)", "")
        })
    }).unwrap_or_else(|| "unknown".into())
}

fn gpu() -> String {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for e in entries.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("card") && n.len() == 5 && n.as_bytes()[4].is_ascii_digit() {
                if let Ok(u) = fs::read_to_string(e.path().join("device/uevent")) {
                    for l in u.lines() {
                        if let Some(drv) = l.strip_prefix("DRIVER=") {
                            if matches!(drv, "nvidia" | "amdgpu" | "i915" | "xe") && seen.insert(drv.to_string()) {
                                out.push(drv.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    if out.is_empty() { "unknown".into() } else { out.join(", ") }
}

fn local_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| { s.connect("1.1.1.1:80")?; s.local_addr() })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn bar(used: u64, total: u64, col: &str) -> String {
    if total == 0 { return String::new(); }
    let f = ((used as f64 / total as f64) * 10.0).round().clamp(0.0, 10.0) as usize;
    format!("{}{}{}{}{}", col, "█".repeat(f), DIM, "░".repeat(10 - f), R)
}

fn ram(col: &str) -> String {
    let (mut t, mut a, mut f) = (0u64, 0u64, 0u64);
    if let Ok(s) = fs::read_to_string("/proc/meminfo") {
        for l in s.lines() {
            let mut it = l.split_whitespace();
            match (it.next(), it.next()) {
                (Some("MemTotal:"), Some(v)) => t = v.parse().unwrap_or(0) / 1024,
                (Some("MemAvailable:"), Some(v)) => a = v.parse().unwrap_or(0) / 1024,
                (Some("MemFree:"), Some(v)) => f = v.parse().unwrap_or(0) / 1024,
                _ => {}
            }
        }
    }
    let u = t.saturating_sub(if a > 0 { a } else { f });
    let p = if t > 0 { ((u as f64 / t as f64) * 100.0).round() as u64 } else { 0 };
    format!("{u}/{t} MiB ({p}%) {}", bar(u, t, col))
}

#[cfg(windows)]
fn disk(_col: &str) -> String { "unknown".into() }

#[cfg(windows)]
fn windows_data() -> &'static str {
    static DATA: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let script = r#"
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$o = Get-CimInstance Win32_OperatingSystem
$c = Get-CimInstance Win32_Processor | Select-Object -First 1
$v = @(Get-CimInstance Win32_VideoController)
$d = Get-CimInstance Win32_LogicalDisk | Where-Object DeviceID -eq $env:SystemDrive
'os=' + $o.Caption
'kernel=' + $o.Version
'uptime=' + [int64]((Get-Date) - $o.LastBootUpTime).TotalSeconds
'cpu=' + $c.Name
'gpu=' + ($v.Name -join ', ')
'display=' + (($v | Where-Object CurrentHorizontalResolution | ForEach-Object { '{0}x{1}@{2}Hz' -f $_.CurrentHorizontalResolution, $_.CurrentVerticalResolution, $_.CurrentRefreshRate }) -join ', ')
'mt=' + $o.TotalVisibleMemorySize
'mf=' + $o.FreePhysicalMemory
'dt=' + $d.Size
'df=' + $d.FreeSpace
$b = Get-CimInstance Win32_Battery | Select-Object -First 1
'bc=' + $b.EstimatedChargeRemaining
'bs=' + $b.BatteryStatus
$keys = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
'pkgs=' + @(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object DisplayName | Sort-Object DisplayName -Unique).Count
$me = Get-CimInstance Win32_Process | Where-Object ProcessId -eq $PID
$app = Get-CimInstance Win32_Process | Where-Object ProcessId -eq $me.ParentProcessId
$sh = Get-CimInstance Win32_Process | Where-Object ProcessId -eq $app.ParentProcessId
'shell=' + ($sh.Name -replace '\.exe$', '')
"#;
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    })
}

#[cfg(windows)]
fn windows_rows(col: &str) -> Vec<(&'static str, String)> {
    let data = windows_data();
    let get = |k: &str| data.lines()
        .find_map(|l| l.split_once('=').filter(|(key, _)| *key == k).map(|(_, v)| v.trim().to_string()))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "unknown".into());
    let num = |k: &str| get(k).parse::<u64>().unwrap_or(0);
    let usage = |t: u64, f: u64, div: u64, unit: &str| {
        if t == 0 { return "unknown".to_string(); }
        let u = t.saturating_sub(f);
        format!("{}/{} {unit} ({}%) {}", u / div, t / div, u * 100 / t, bar(u, t, col))
    };
    let s = num("uptime");
    vec![
        ("os", get("os")), ("kernel", get("kernel")),
        ("uptime", format!("{}h {}m", s / 3600, (s / 60) % 60)),
        ("de/wm", "Explorer".into()),
        ("pkgs", format!("{} (programs)", get("pkgs"))), ("shell", get("shell")),
        ("term", if env::var("WT_SESSION").is_ok() { "Windows Terminal".into() }
            else { env::var("TERM_PROGRAM").unwrap_or_else(|_| "Console Host".into()) }), ("cpu", get("cpu")), ("gpu", get("gpu")),
        ("display", get("display")),
        ("memory", usage(num("mt"), num("mf"), 1024, "MiB")),
        ("disk", usage(num("dt"), num("df"), 1 << 30, "GiB")),
    ]
}

#[cfg(unix)]
fn disk(col: &str) -> String {
    unsafe {
        let path = std::ffi::CString::new("/").unwrap();
        let mut st: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(path.as_ptr(), &mut st) == 0 {
            let bs = st.f_frsize as u64;
            let t = (st.f_blocks as u64).saturating_mul(bs);
            let u = t.saturating_sub((st.f_bavail as u64).saturating_mul(bs));
            let p = if t > 0 { ((u as f64 / t as f64) * 100.0).round() as u64 } else { 0 };
            return format!("{}/{} GiB ({p}%) {}", u / (1 << 30), t / (1 << 30), bar(u, t, col));
        }
    }
    "unknown".into()
}

fn edid_hz(edid: &[u8]) -> Option<u32> {
    if edid.len() < 128 { return None; }
    let mut best = 0u32;
    for base in [54usize, 72, 90, 108] {
        let d = &edid[base..base + 18];
        let pclk = u16::from_le_bytes([d[0], d[1]]) as u32 * 10_000;
        if pclk == 0 { continue; }
        let h_active = (((d[4] as u32) >> 4) << 8) | (d[2] as u32);
        let h_blank = (((d[4] as u32) & 0x0f) << 8) | (d[3] as u32);
        let v_active = (((d[7] as u32) >> 4) << 8) | (d[5] as u32);
        let v_blank = (((d[7] as u32) & 0x0f) << 8) | (d[6] as u32);
        let (h_tot, v_tot) = (h_active + h_blank, v_active + v_blank);
        if h_tot > 0 && v_tot > 0 {
            let hz = ((pclk as f64) / (h_tot as f64 * v_tot as f64)).round() as u32;
            if hz > best { best = hz; }
        }
    }
    (best > 0).then_some(best)
}

#[cfg(target_os = "linux")]
fn current_mode(card: &str) -> Vec<String> {
    use std::os::fd::AsRawFd;

    #[repr(C)]
    #[derive(Default)]
    struct Res { ptrs: [u64; 4], counts: [u32; 4], limits: [u32; 4] }

    #[repr(C)]
    #[derive(Default)]
    struct Crtc {
        connectors: u64,
        head: [u32; 6],
        mode_valid: u32,
        clock: u32,
        timings: [u16; 10],
        tail: [u32; 3],
        name: [u8; 32],
    }

    // DRM_IOWR('d', nr, T)
    fn req<T>(nr: u64) -> u64 { (3u64 << 30) | ((std::mem::size_of::<T>() as u64) << 16) | (0x64 << 8) | nr }

    let mut out = Vec::new();
    let Ok(file) = fs::File::open(format!("/dev/dri/{card}")) else { return out };
    let fd = file.as_raw_fd();

    let mut res = Res::default();
    if unsafe { libc::ioctl(fd, req::<Res>(0xA0) as _, &mut res) } != 0 { return out; }
    let mut ids = vec![0u32; res.counts[1] as usize];
    let mut res2 = Res::default();
    res2.ptrs[1] = ids.as_mut_ptr() as u64;
    res2.counts[1] = res.counts[1];
    if unsafe { libc::ioctl(fd, req::<Res>(0xA0) as _, &mut res2) } != 0 { return out; }

    for id in ids {
        let mut c = Crtc::default();
        c.head[1] = id;
        if unsafe { libc::ioctl(fd, req::<Crtc>(0xA1) as _, &mut c) } != 0 || c.mode_valid == 0 { continue; }
        // timings: 0 hdisplay, 3 htotal, 5 vdisplay, 8 vtotal
        let (w, ht, h, vt) = (c.timings[0], c.timings[3] as u64, c.timings[5], c.timings[8] as u64);
        if ht == 0 || vt == 0 { continue; }
        let hz = (c.clock as f64 * 1000.0 / (ht * vt) as f64).round() as u32;
        out.push(format!("{w}x{h}@{hz}Hz"));
    }
    out
}

#[cfg(target_os = "linux")]
fn active_modes() -> Vec<String> {
    let mut cards = Vec::new();
    for e in fs::read_dir("/sys/class/drm").into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        // tylko karty z podlaczonym ekranem, zeby nie budzic drugiego GPU
        if let Some((card, _)) = n.split_once('-') {
            if fs::read_to_string(e.path().join("status")).unwrap_or_default().trim() == "connected"
                && !cards.contains(&card.to_string()) {
                cards.push(card.to_string());
            }
        }
    }
    cards.sort();
    cards.iter().flat_map(|c| current_mode(c)).collect()
}

fn display() -> String {
    #[cfg(target_os = "linux")]
    {
        let modes = active_modes();
        if !modes.is_empty() { return modes.join(", "); }
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for e in entries.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("card") && n.contains('-') {
                if fs::read_to_string(e.path().join("status")).unwrap_or_default().trim() == "connected" {
                    if let Some(m) = fs::read_to_string(e.path().join("modes")).ok().and_then(|s| s.lines().next().map(|x| x.trim().to_string())) {
                        if m.is_empty() { continue; }
                        let hz = fs::read(e.path().join("edid")).ok().and_then(|b| edid_hz(&b));
                        let label = match hz { Some(h) => format!("{m}@{h}Hz"), None => m };
                        if seen.insert(label.clone()) { out.push(label); }
                    }
                }
            }
        }
    }
    if out.is_empty() { "unknown".into() } else { out.join(", ") }
}

fn pkgs() -> String {
    let mut out = Vec::new();
    if let Ok(es) = fs::read_dir("/var/lib/pacman/local") {
        let n = es.flatten().filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !e.file_name().to_string_lossy().starts_with('.')).count();
        if n > 0 { out.push(format!("{n} (pacman)")); }
    }
    if let Ok(s) = fs::read_to_string("/var/lib/dpkg/status") {
        let n = s.lines().filter(|l| *l == "Status: install ok installed").count();
        if n > 0 { out.push(format!("{n} (dpkg)")); }
    }
    if Path::new("/var/lib/rpm").exists() {
        if let Ok(o) = std::process::Command::new("rpm").arg("-qa").output() {
            let n = String::from_utf8_lossy(&o.stdout).lines().count();
            if n > 0 { out.push(format!("{n} (rpm)")); }
        }
    }
    let home = env::var("HOME").unwrap_or_default();
    let fp: usize = [format!("{home}/.local/share/flatpak/app"), "/var/lib/flatpak/app".into()].iter()
        .filter_map(|d| fs::read_dir(d).ok())
        .map(|es| es.flatten().filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false)).count())
        .sum();
    if fp > 0 { out.push(format!("{fp} (flatpak)")); }
    if out.is_empty() { "unknown".into() } else { out.join(", ") }
}

fn uptime() -> String {
    let s = fs::read_to_string("/proc/uptime").ok().and_then(|x| x.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0) as u64;
    let (m, h, d) = ((s / 60) % 60, (s / 3600) % 24, s / 86400);
    if d > 0 { format!("{d}d {h}h {m}m") } else { format!("{h}h {m}m") }
}

#[cfg(unix)]
fn battery() -> Option<String> {
    let mut out = Vec::new();
    for e in fs::read_dir("/sys/class/power_supply").ok()?.flatten() {
        let read = |f: &str| fs::read_to_string(e.path().join(f)).unwrap_or_default().trim().to_string();
        // scope=Device to baterie myszek, padow itp.
        if read("type") != "Battery" || read("scope") == "Device" { continue; }
        let cap = read("capacity");
        if cap.is_empty() { continue; }
        let state = match read("status").as_str() {
            "Charging" => " (charging)",
            "Discharging" => " (discharging)",
            "Full" => " (full)",
            "Not charging" => " (plugged in)",
            _ => "",
        };
        out.push(format!("{cap}%{state}"));
    }
    (!out.is_empty()).then(|| out.join(", "))
}

#[cfg(windows)]
fn battery() -> Option<String> {
    let get = |k: &str| windows_data().lines()
        .find_map(|l| l.strip_prefix(k).and_then(|v| v.strip_prefix('=')))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let cap = get("bc")?;
    let state = match get("bs").as_deref() {
        Some("1") => " (discharging)",
        Some("2") => " (plugged in)",
        Some("6" | "7" | "8" | "9") => " (charging)",
        _ => "",
    };
    Some(format!("{cap}%{state}"))
}

// kolory ANSI w klasycznej konsoli Windowsa
#[cfg(windows)]
fn enable_ansi() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n: u32) -> isize;
        fn GetConsoleMode(h: isize, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: isize, mode: u32) -> i32;
    }
    unsafe {
        let h = GetStdHandle(-11i32 as u32);
        let mut mode = 0u32;
        if GetConsoleMode(h, &mut mode) != 0 { SetConsoleMode(h, mode | 4); }
    }
}

fn render_fetch(override_os: Option<&str>, no_logo: bool, t0: Instant) -> String {
    let (os_id, os_pretty, like) = os_release();
    let mut cands = vec![override_os.map(str::to_lowercase).unwrap_or(if cfg!(windows) { "windows".into() } else { os_id })];
    if override_os.is_none() { cands.extend(like); }

    let (col, art, unsupported) = match cands.iter().find_map(|c| if c == "linux" { None } else { logo(c) }) {
        Some((c, l)) => (c, l, false),
        None => { let (c, l) = logo("linux").unwrap(); (c, l, true) }
    };

    let user = env::var("USER").or_else(|_| env::var("USERNAME")).unwrap_or_else(|_| "user".into());
    let host = fs::read_to_string("/etc/hostname").ok().or_else(|| env::var("COMPUTERNAME").ok()).unwrap_or_else(|| "host".into()).trim().to_string();
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim().split('-').next().unwrap_or("unknown").to_string();
    let shell = Path::new(&env::var("SHELL").unwrap_or_default()).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "unknown".into());
    let de = env::var("XDG_CURRENT_DESKTOP").or_else(|_| env::var("DESKTOP_SESSION")).unwrap_or_else(|_| "unknown".into());
    let term = env::var("TERM_PROGRAM").or_else(|_| env::var("TERMINAL")).or_else(|_| env::var("TERM")).unwrap_or_else(|_| "unknown".into());

    let mut rows = vec![
        ("os", os_pretty), ("kernel", kernel), ("uptime", uptime()), ("pkgs", pkgs()),
        ("shell", shell), ("de/wm", de), ("term", term), ("ip", local_ip()),
        ("display", display()), ("cpu", cpu()), ("gpu", gpu()),
        ("memory", ram(col)), ("disk", disk(col)),
    ];
    if let Some(b) = battery() { rows.push(("battery", b)); }
    let time_idx = rows.len();
    rows.push(("time", "0.00 ms".into()));
    #[cfg(windows)]
    {
        for (k, v) in windows_rows(col) {
            if let Some(row) = rows.iter_mut().find(|r| r.0 == k) { row.1 = v; }
        }
    }

    let build_box = |rows: &[(&str, String)]| -> Vec<String> {
        let title = format!("{B}{col}{user}{R}@{B}{host}{R}");
        let content: Vec<String> = rows.iter().map(|(k, v)| format!(" {col}{k:<7}{R} {DIM}|{R} {v}")).collect();
        let w = std::iter::once(vis_len(&title)).chain(content.iter().map(|c| vis_len(c))).max().unwrap_or(0) + 1;
        let top = format!("{col}+- {title} {col}{}{R}", "-".repeat(w.saturating_sub(vis_len(&title) + 2))) + &format!("{col}+{R}");
        let bot = format!("{col}+{}", "-".repeat(w + 1)) + &format!("{col}+{R}");
        let dots = (1..=6).map(|i| format!("\x1b[3{i}m●{R}")).collect::<Vec<_>>().join(" ");
        let mut lines = vec![top];
        for c in content {
            lines.push(format!("{col}|{R}{c}{}{col}|{R}", " ".repeat(w.saturating_sub(vis_len(&c)))));
        }
        lines.push(bot);
        lines.push(format!("  {dots}"));
        lines
    };

    let render = |box_lines: &[String]| -> String {
        if no_logo { return box_lines.join("\n") + "\n"; }
        let mut lines: Vec<String> = art.iter().map(|s| (*s).to_string()).collect();
        let base_w = lines.iter().map(|s| s.len()).max().unwrap_or(0);
        if unsupported {
            lines.push(format!("{}{}", " ".repeat(base_w.saturating_sub(14) / 2), "UNSUPPORTED OS"));
        }
        let lw = lines.iter().map(|s| s.len()).max().unwrap_or(0);
        let total = lines.len().max(box_lines.len());
        let off = total.saturating_sub(lines.len()) / 2;
        let mut out = String::new();
        for i in 0..total {
            let l = if i >= off && i - off < lines.len() { &lines[i - off] } else { "" };
            let r = box_lines.get(i).map(String::as_str).unwrap_or("");
            out.push_str(&format!("{B}{col}{l:<lw$}{R}  {r}\n"));
        }
        out
    };

    let mut out = render(&build_box(&rows));
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    rows[time_idx].1 = format!("{ms:.2} ms");
    out = render(&build_box(&rows));
    let ms2 = t0.elapsed().as_secs_f64() * 1000.0;
    if (ms2 - ms).abs() >= 0.01 {
        rows[time_idx].1 = format!("{ms2:.2} ms");
        out = render(&build_box(&rows));
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("Usage: fetchy [--no-logo] [--os NAME] [--support] [--bench] [--version] [--help]");
        return;
    }
    if args.iter().any(|a| a == "-v" || a == "--version") { println!("fetchy {VERSION}"); return; }
    if args.iter().any(|a| a == "--support") { println!("Supported OS: {}", SUPPORTED_OS.join(", ")); return; }

    let no_logo = args.iter().any(|a| a == "--no-logo");
    if args.iter().any(|a| a == "--bench") {
        let total_t0 = Instant::now();
        let mut sum = 0.0f64;
        for os_name in SUPPORTED_OS {
            let t0 = Instant::now();
            let out = render_fetch(Some(os_name), no_logo, t0);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            sum += ms;
            #[cfg(windows)]
            enable_ansi();
            print!("{out}");
            println!("{B}bench --os {os_name}{R}: {ms:.2} ms\n");
        }
        let total_ms = total_t0.elapsed().as_secs_f64() * 1000.0;
        let avg = sum / SUPPORTED_OS.len() as f64;
        println!("{B}bench total{R}: {total_ms:.2} ms | avg: {avg:.2} ms ({} OS)", SUPPORTED_OS.len());
        return;
    }

    let t0 = Instant::now();
    let override_os = args.iter().position(|a| a == "--os").and_then(|i| args.get(i + 1)).map(String::as_str);
    let out = render_fetch(override_os, no_logo, t0);
    #[cfg(windows)]
    enable_ansi();
    print!("{out}");
}
