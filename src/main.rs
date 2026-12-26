use std::collections::HashSet;
use std::env;
use std::fs;
use std::net::UdpSocket;
use std::path::Path;
use std::time::Instant;

const VERSION: &str = "2.4.1";
const R: &str = "\x1b[0m";
const B: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

const SUPPORTED_OS: &[&str] = &[
    "cachyos", "arch", "endeavouros", "manjaro", "ubuntu", "mint", "pop",
    "debian", "kali", "fedora", "opensuse", "alpine", "gentoo", "void", "nixos", "linux",
];

fn logo(id: &str) -> Option<(&'static str, &'static [&'static str])> {
    match id {
        "cachyos" => Some(("\x1b[38;5;48m", &["    ______    ", "  /  _____/   ", " /  /   __    ", " /  /  /_/    ", " \\  \\_____    ", "  \\_______/   "])),
        "arch" => Some(("\x1b[38;5;51m", &["       /\\       ", "      /  \\      ", "     /\\   \\     ", "    /      \\    ", "   /   ,,   \\   ", "  /   |  |   \\  ", " /_-''    ''-_\\ "])),
        "endeavouros" => Some(("\x1b[38;5;135m", &["     /''''.     ", "   .'  __  '.   ", " .'  .'  '-. \\  ", " '...........'  "])),
        "manjaro" => Some(("\x1b[38;5;41m", &["  +----+  +--+  ", "  |    |  |  |  ", "  |  +-+  |  |  ", "  |  | |  |  |  ", "  +--+ +--+--+  "])),
        "ubuntu" => Some(("\x1b[38;5;208m", &["     .----.     ", "   .' (o)  '.   ", "  | (o)  (o) |  ", "   '.  (o) .'   ", "     '----'     "])),
        "mint" => Some(("\x1b[38;5;77m", &["  +----------+  ", "  |  _    _  |  ", "  | | |__| | |  ", "  | |_|  |_| |  ", "  +----------+  "])),
        "pop" => Some(("\x1b[38;5;45m", &["  +--------+    ", "  | +--+   |    ", "  | +--+ +-+    ", "  | |           ", "  +-+           "])),
        "debian" => Some(("\x1b[38;5;197m", &["     .----.     ", "   .' .--. '.   ", "  |  | ( )   |  ", "   \\  '--'      ", "    '._         "])),
        "kali" => Some(("\x1b[38;5;33m", &["     .----.     ", "    / .-.  \\    ", "   / /   \\  \\   ", "  / /     \\  \\  ", "  '--'     '--' "])),
        "fedora" => Some(("\x1b[38;5;39m", &["    .------.    ", "  .'  ____/     ", " |   |___/      ", " |   |          ", "  \\  |          "])),
        "opensuse" => Some(("\x1b[38;5;118m", &["   .--------.   ", "  |  .----.  |  ", "  | | (oo) | |  ", "   \\ '--'  /   ", "    '------'    "])),
        "alpine" => Some(("\x1b[38;5;68m", &["     /''\\       ", "    /   \\  /\\   ", "   /____\\/____\\"])),
        "gentoo" => Some(("\x1b[38;5;141m", &["    .------.    ", "  .' .----. '.  ", "   \\  '----'  /   ", "     '------'   "])),
        "void" => Some(("\x1b[38;5;71m", &["    .------.    ", "  .' .----. '.  ", "  | | ____ | |  ", "   \\ '------' /   "])),
        "nixos" => Some(("\x1b[38;5;111m", &["   \\   |   /    ", "  -----+-----   ", "      /  |  \\   "])),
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

fn display() -> String {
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

fn render_fetch(override_os: Option<&str>, no_logo: bool, t0: Instant) -> String {
    let (os_id, os_pretty, like) = os_release();
    let mut cands = vec![override_os.map(str::to_lowercase).unwrap_or(os_id)];
    if override_os.is_none() { cands.extend(like); }

    let (col, art, unsupported) = match cands.iter().find_map(|c| if c == "linux" { None } else { logo(c) }) {
        Some((c, l)) => (c, l, false),
        None => { let (c, l) = logo("linux").unwrap(); (c, l, true) }
    };

    let user = env::var("USER").unwrap_or_else(|_| "user".into());
    let host = fs::read_to_string("/etc/hostname").unwrap_or_else(|_| "host".into()).trim().to_string();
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
    let time_idx = rows.len();
    rows.push(("time", "0.00 ms".into()));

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
    print!("{}", render_fetch(override_os, no_logo, t0));
}
