//! systemd service helpers for `zapret2`.

use std::process::Command;

use super::{Ctx, SERVICE};

#[derive(Clone, Debug, Default)]
pub struct ServiceStatus {
    pub active: bool,
    pub enabled: bool,
    pub state: String,
    pub uptime: String,
    pub pids: Vec<u32>,
}

pub fn status() -> ServiceStatus {
    let state = capture("systemctl", &["is-active", SERVICE]);
    let active = state.trim() == "active";
    let enabled_raw = capture("systemctl", &["is-enabled", SERVICE]);
    let enabled = matches!(
        enabled_raw.trim(),
        "enabled" | "enabled-runtime" | "static" | "alias"
    );

    let uptime = if active {
        uptime_string()
    } else {
        String::new()
    };

    ServiceStatus {
        active,
        enabled,
        state: if state.trim().is_empty() {
            "unknown".into()
        } else {
            state.trim().to_string()
        },
        uptime,
        pids: nfqws_pids(),
    }
}

fn capture(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn uptime_string() -> String {
    let raw = capture(
        "systemctl",
        &[
            "show",
            SERVICE,
            "-p",
            "ActiveEnterTimestampMonotonic",
            "--value",
        ],
    );
    let enter_us: u64 = raw.trim().parse().unwrap_or(0);
    if enter_us == 0 {
        return String::new();
    }
    let uptime_s = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| {
            s.split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
        })
        .unwrap_or(0.0);
    let started = enter_us as f64 / 1_000_000.0;
    let secs = (uptime_s - started).max(0.0) as u64;
    format_duration(secs)
}

fn format_duration(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    if d > 0 {
        format!("{d}д {h}ч {m}м")
    } else if h > 0 {
        format!("{h}ч {m}м")
    } else if m > 0 {
        format!("{m}м {s}с")
    } else {
        format!("{s}с")
    }
}

fn nfqws_pids() -> Vec<u32> {
    // Prefer pidfiles written by zapret2's init script.
    let mut pids = Vec::new();
    if let Ok(dir) = std::fs::read_dir("/var/run") {
        for entry in dir.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("nfqws2_") && name.ends_with(".pid") {
                if let Ok(text) = std::fs::read_to_string(entry.path()) {
                    if let Ok(pid) = text.trim().parse::<u32>() {
                        if std::path::Path::new(&format!("/proc/{pid}")).exists() {
                            pids.push(pid);
                        }
                    }
                }
            }
        }
    }
    if pids.is_empty() {
        let out = Command::new("pgrep")
            .args(["-f", "nfq2/nfqws2"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        pids = out
            .lines()
            .filter_map(|l| l.trim().parse::<u32>().ok())
            .collect();
    }
    pids.sort_unstable();
    pids.dedup();
    pids
}

fn systemctl(ctx: &Ctx, verb: &str) -> Result<String, String> {
    ctx.run_sudo("systemctl", &[verb, SERVICE])?;
    Ok(format!("systemctl {verb} {SERVICE}: готово"))
}

pub fn start(ctx: &Ctx) -> Result<String, String> {
    systemctl(ctx, "start")
}
pub fn stop(ctx: &Ctx) -> Result<String, String> {
    systemctl(ctx, "stop")
}
pub fn restart(ctx: &Ctx) -> Result<String, String> {
    systemctl(ctx, "restart")
}
pub fn enable(ctx: &Ctx) -> Result<String, String> {
    systemctl(ctx, "enable")
}
pub fn disable(ctx: &Ctx) -> Result<String, String> {
    systemctl(ctx, "disable")
}

/// Enabled/disabled state plus a human-readable error when journal is unreadable.
pub fn journal(lines: usize) -> Result<Vec<String>, String> {
    let out = Command::new("journalctl")
        .args([
            "-u",
            SERVICE,
            "-n",
            &lines.to_string(),
            "--no-pager",
            "-o",
            "short-iso",
        ])
        .output()
        .map_err(|e| format!("journalctl: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() && stdout.trim().is_empty() {
        return Err(if stderr.trim().is_empty() {
            "journalctl недоступен".to_string()
        } else {
            stderr.trim().to_string()
        });
    }
    Ok(stdout.lines().map(str::to_string).collect())
}
