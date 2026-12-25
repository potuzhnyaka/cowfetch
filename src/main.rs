use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;
use sysinfo::{Disks, Networks, System};

// ─── Gentoo palette (256-color ANSI) ───
const RESET:   &str = "\x1b[0m";
const BOLD:    &str = "\x1b[1m";
const PINK:    &str = "\x1b[38;5;212m"; // #ff87d7  ярко-розовый
const MAGENTA: &str = "\x1b[38;5;205m"; // #ff5faf  глубокий розовый (корова)
const PURPLE:  &str = "\x1b[38;5;141m"; // #af87ff  сиреневый (метки)
const DIM:     &str = "\x1b[38;5;240m";

// ─── helpers ───

fn os_pretty_name() -> String {
    fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|c| {
            c.lines().find_map(|l| {
                l.strip_prefix("PRETTY_NAME=")
                    .map(|s| s.trim_matches('"').to_string())
            })
        })
        .unwrap_or_else(|| "Linux".into())
}

fn detect_de() -> String {
    ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION", "XDG_SESSION_DESKTOP"]
        .iter()
        .find_map(|v| env::var(v).ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "unknown".into())
}

fn which(name: &str) -> bool {
    env::var("PATH")
        .map(|p| p.split(':').any(|d| Path::new(d).join(name).exists()))
        .unwrap_or(false)
}

fn package_count() -> Option<(String, usize)> {
    let checks = [
        ("pacman",     "pacman -Q 2>/dev/null | wc -l"),
        ("dpkg",       "dpkg-query -W -f='${Package}\\n' 2>/dev/null | wc -l"),
        ("rpm",        "rpm -qa 2>/dev/null | wc -l"),
        ("apk",        "apk info 2>/dev/null | wc -l"),
        ("xbps",       "xbps-query -l 2>/dev/null | wc -l"),
        ("emerge",     "ls -d /var/db/pkg/*/* 2>/dev/null | wc -l"),
    ];
    for (name, cmd) in checks {
        let bin = match name { "dpkg" => "dpkg-query", "xbps" => "xbps-query", _ => name };
        if !which(bin) { continue; }
        if let Ok(out) = Command::new("sh").arg("-c").arg(cmd).output() {
            let n: usize = String::from_utf8_lossy(&out.stdout)
                .trim().parse().unwrap_or(0);
            if n > 0 {
                return Some((name.to_string(), n));
            }
        }
    }
    None
}

fn battery() -> Option<String> {
    let dir = Path::new("/sys/class/power_supply");
    for entry in fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        let typ = fs::read_to_string(path.join("type")).ok()?;
        if typ.trim() != "Battery" { continue; }
        let cap = fs::read_to_string(path.join("capacity")).ok()?;
        let status = fs::read_to_string(path.join("status"))
            .ok().map(|s| s.trim().to_string()).unwrap_or_default();
        return Some(format!("{}% ({})", cap.trim(), status));
    }
    None
}

fn local_ip() -> String {
    let nets = Networks::new_with_refreshed_list();
    nets.iter()
        .flat_map(|(_, d)| d.ip_networks().iter())
        .find_map(|ipn| {
            let ip = ipn.addr;
            if !ip.is_loopback() && ip.is_ipv4() {
                Some(ip.to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "n/a".into())
}

fn main() {
    // ─── sys ───
    let mut sys = System::new_all();
    thread::sleep(Duration::from_millis(100));
    sys.refresh_cpu_usage();

    // ─── Данные ───
    let os         = os_pretty_name();
    let kernel     = System::kernel_version().unwrap_or_else(|| "unknown".into());
    let hostname   = System::host_name().unwrap_or_else(|| "unknown".into());
    let user       = env::var("USER").unwrap_or_else(|_| "user".into());
    let shell_full = env::var("SHELL").unwrap_or_default();
    let shell      = shell_full.rsplit('/').next().unwrap_or("sh");
    let term       = env::var("TERM").unwrap_or_else(|_| "unknown".into());
    let de         = detect_de();
    let ip         = local_ip();

    let uptime = System::uptime();
    let (h, m) = (uptime / 3600, (uptime % 3600) / 60);

    let cpu       = sys.cpus().first()
        .map(|c| c.brand().trim().to_string()).unwrap_or_default();
    let cores     = sys.cpus().len();
    let cpu_usage = if cores > 0 {
        sys.cpus().iter().map(|c| c.cpu_usage()).sum::<f32>() / cores as f32
    } else { 0.0 };

    let total_mem  = sys.total_memory() / 1024 / 1024;
    let used_mem   = sys.used_memory()  / 1024 / 1024;
    let mem_pct    = if total_mem > 0 { used_mem * 100 / total_mem } else { 0 };
    let total_swap = sys.total_swap() / 1024 / 1024;
    let used_swap  = sys.used_swap()  / 1024 / 1024;

    let load = System::load_average();

    let disks = Disks::new_with_refreshed_list();
    let disk_root = disks.list().iter()
        .find(|d| d.mount_point() == Path::new("/"))
        .map(|d| {
            let total = d.total_space() / 1024 / 1024 / 1024;
            let avail = d.available_space() / 1024 / 1024 / 1024;
            let used  = total.saturating_sub(avail);
            let pct   = if total > 0 { used * 100 / total } else { 0 };
            format!("{used}G / {total}G ({pct}%)")
        })
        .unwrap_or_else(|| "n/a".into());

    // ─── ASCII-cow ───
    let logo_raw = [
        r"         ^__^",
        r"         (oo)\_______",
        r"         (__)\       )\/\ ",
        r"             ||----w |",
        r"             ||     ||",
    ];
    let max_w = logo_raw.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let logo_colored: Vec<String> = logo_raw.iter()
        .map(|l| {
            let pad = max_w - l.chars().count();
            format!("{BOLD}{MAGENTA}{l}{}{RESET}", " ".repeat(pad))
        })
        .collect();
    let blank = " ".repeat(max_w);

    // ─── Шапка ───
    let header = format!(
        "{BOLD}{PINK}{user}{RESET}{BOLD}{PURPLE}@{hostname}{RESET}"
    );
    let sep = format!(
        "{DIM}{}{RESET}",
        "─".repeat(user.chars().count() + hostname.chars().count() + 1)
    );

    let row = |label: &str, value: &str| -> String {
        format!("{BOLD}{PURPLE}{label:<9}{RESET} {value}")
    };

    // ─── Info ───
    let mut info: Vec<String> = vec![header, sep];
    info.push(row("OS",       &os));
    info.push(row("Kernel",   &kernel));
    info.push(row("Uptime",   &format!("{h}h {m}m")));
    info.push(row("Shell",    shell));
    info.push(row("Term",     &term));
    info.push(row("DE/WM",    &de));
    info.push(row("IP",       &ip));
    info.push(row("CPU",      &format!("{cpu} ({cores})")));
    info.push(row("Load",     &format!("{:.2} {:.2} {:.2}", load.one, load.five, load.fifteen)));
    info.push(row("CPU %",    &format!("{:.1}%", cpu_usage)));
    info.push(row("Memory",   &format!("{used_mem}M / {total_mem}M ({mem_pct}%)")));
    info.push(row("Swap",     &format!("{used_swap}M / {total_swap}M")));
    info.push(row("Disk /",   &disk_root));

    if let Some(b) = battery() {
        info.push(row("Battery", &b));
    }
    if let Some((mgr, n)) = package_count() {
        info.push(row("Packages", &format!("{n} ({mgr})")));
    }

    // ─── idfk ───
    let lines = logo_colored.len().max(info.len());
    for i in 0..lines {
        let l = logo_colored.get(i).map(String::as_str).unwrap_or(&blank);
        let r = info.get(i).map(String::as_str).unwrap_or("");
        println!("{l} {r}");
    }
}
