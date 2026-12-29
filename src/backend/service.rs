//! Service-manager helpers for `zapret2` (systemd, OpenRC, runit).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use super::{has_command, Ctx, SERVICE};

const RUNIT_SOURCE_DIRS: [&str; 2] = ["/etc/runit/sv", "/etc/sv"];
const RUNIT_ACTIVE_DIRS: [&str; 5] = [
    "/var/service",
    "/run/runit/service",
    "/etc/runit/runsvdir/default",
    "/etc/service",
    "",
];
const RUNIT_LOG_FILE: &str = "/var/log/zapret2/current";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitSystem {
    Systemd,
    OpenRc,
    Runit,
    Unknown,
}

impl InitSystem {
    pub fn detect() -> Self {
        let pid1 = pid1_name();
        if pid1 == "systemd"
            || (Path::new("/run/systemd/system").is_dir() && has_command("systemctl"))
        {
            return Self::Systemd;
        }
        if openrc_detected(&pid1) {
            return Self::OpenRc;
        }
        if runit_detected(&pid1) {
            return Self::Runit;
        }
        if has_command("rc-update")
            && has_command("rc-service")
            && Path::new("/etc/init.d").is_dir()
        {
            return Self::OpenRc;
        }
        if has_command("sv")
            && (Path::new("/etc/sv").is_dir() || Path::new("/etc/runit/sv").is_dir())
        {
            return Self::Runit;
        }
        Self::Unknown
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Systemd => "systemd",
            Self::OpenRc => "OpenRC",
            Self::Runit => "runit",
            Self::Unknown => "unknown",
        }
    }

    /// Human-readable command that performs `verb` with the detected manager.
    pub fn command_hint(self, verb: &str) -> String {
        match self {
            Self::Systemd => format!("systemctl {verb} {SERVICE}"),
            Self::OpenRc => match verb {
                "enable" => format!("rc-update add {SERVICE}"),
                "disable" => format!("rc-update del {SERVICE}"),
                _ => format!("rc-service {SERVICE} {verb}"),
            },
            Self::Runit => {
                let paths = runit_paths();
                match verb {
                    "enable" => format!(
                        "ln -s {} {} && rm -f {}",
                        paths.source.display(),
                        paths.active.display(),
                        runit_down_file(&paths).display()
                    ),
                    "disable" => format!("touch {}", runit_down_file(&paths).display()),
                    "start" => format!("sv up {}", paths.active.display()),
                    "stop" => format!("sv down {}", paths.active.display()),
                    "restart" => format!("sv restart {}", paths.active.display()),
                    _ => format!("sv {verb} {}", paths.active.display()),
                }
            }
            Self::Unknown => format!("# {verb} {SERVICE}"),
        }
    }

    /// Short description of the log source used by the Logs tab.
    pub fn logs_hint(self) -> &'static str {
        match self {
            Self::Systemd => "journalctl -u zapret2",
            Self::OpenRc => "syslog (/var/log/messages)",
            Self::Runit => RUNIT_LOG_FILE,
            Self::Unknown => "system logs",
        }
    }
}

pub fn manager() -> InitSystem {
    InitSystem::detect()
}

#[derive(Clone, Debug)]
struct RunitPaths {
    source: PathBuf,
    active: PathBuf,
    persistent: Option<PathBuf>,
}

#[derive(Clone, Debug, Default)]
pub struct ServiceStatus {
    pub active: bool,
    pub enabled: bool,
    pub state: String,
    pub uptime: String,
    pub pids: Vec<u32>,
}

pub fn status() -> ServiceStatus {
    let manager = InitSystem::detect();
    let (active, state) = match manager {
        InitSystem::Systemd => systemd_state(),
        InitSystem::OpenRc => openrc_state(),
        InitSystem::Runit => runit_state(),
        InitSystem::Unknown => (false, "unknown".to_string()),
    };
    let enabled = match manager {
        InitSystem::Systemd => systemd_enabled(),
        InitSystem::OpenRc => openrc_enabled(),
        InitSystem::Runit => runit_enabled(&runit_paths()),
        InitSystem::Unknown => false,
    };
    let pids = nfqws_pids();
    let uptime = if active {
        let secs = if manager == InitSystem::Systemd {
            systemd_uptime().or_else(|| process_uptime(&pids))
        } else {
            process_uptime(&pids)
        };
        secs.map(format_duration).unwrap_or_default()
    } else {
        String::new()
    };

    ServiceStatus {
        active,
        enabled,
        state,
        uptime,
        pids,
    }
}

fn pid1_name() -> String {
    if let Ok(text) = fs::read_to_string("/proc/1/comm") {
        let name = text.trim().to_ascii_lowercase();
        if !name.is_empty() {
            return name;
        }
    }
    if let Ok(bytes) = fs::read("/proc/1/cmdline") {
        let raw = String::from_utf8_lossy(&bytes);
        let first = raw.split('\0').next().unwrap_or("");
        if let Some(name) = Path::new(first).file_name().and_then(|n| n.to_str()) {
            return name.to_ascii_lowercase();
        }
    }
    String::new()
}

fn openrc_detected(pid1: &str) -> bool {
    if pid1 == "openrc-init" || Path::new("/run/openrc").is_dir() {
        return true;
    }
    if let Ok(inittab) = fs::read_to_string("/etc/inittab") {
        if inittab
            .lines()
            .any(|line| line.contains("sysinit") && line.contains("openrc"))
        {
            return true;
        }
    }
    false
}

fn runit_detected(pid1: &str) -> bool {
    pid1 == "runit"
        || Path::new("/run/runit").is_dir()
        || Path::new("/etc/runit/sv").is_dir()
        || (Path::new("/etc/sv").is_dir() && Path::new("/var/service").exists())
}

fn systemd_state() -> (bool, String) {
    let out = run("systemctl", &["is-active", SERVICE]);
    let raw = out.stdout.trim();
    let state = if raw.is_empty() { "unknown" } else { raw };
    (state == "active", state.to_string())
}

fn systemd_enabled() -> bool {
    let raw = run("systemctl", &["is-enabled", SERVICE]);
    matches!(
        raw.stdout.trim(),
        "enabled" | "enabled-runtime" | "static" | "alias"
    )
}

fn systemd_uptime() -> Option<u64> {
    let raw = run(
        "systemctl",
        &[
            "show",
            SERVICE,
            "-p",
            "ActiveEnterTimestampMonotonic",
            "--value",
        ],
    );
    let enter_us: u64 = raw.stdout.trim().parse().ok()?;
    if enter_us == 0 {
        return None;
    }
    let uptime_s = proc_uptime()?;
    let started = enter_us as f64 / 1_000_000.0;
    Some((uptime_s - started).max(0.0) as u64)
}

fn proc_uptime() -> Option<f64> {
    fs::read_to_string("/proc/uptime")
        .ok()?
        .split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
}

fn process_uptime(pids: &[u32]) -> Option<u64> {
    if pids.is_empty() {
        return None;
    }
    let uptime_s = proc_uptime()?;
    let mut oldest: Option<f64> = None;
    for pid in pids {
        let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        let Some((_, rest)) = stat.rsplit_once(')') else {
            continue;
        };
        let fields: Vec<&str> = rest.split_whitespace().collect();
        // Field 3 is the first token after ") "; starttime is field 22.
        let Some(ticks) = fields.get(19).and_then(|v| v.parse::<f64>().ok()) else {
            continue;
        };
        // Linux USER_HZ is 100 on supported architectures.
        let start_s = ticks / 100.0;
        oldest = Some(match oldest {
            Some(v) => v.min(start_s),
            None => start_s,
        });
    }
    let start = oldest?;
    Some((uptime_s - start).max(0.0) as u64)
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
    if let Ok(dir) = fs::read_dir("/var/run") {
        for entry in dir.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("nfqws2_") && name.ends_with(".pid") {
                if let Ok(text) = fs::read_to_string(entry.path()) {
                    if let Ok(pid) = text.trim().parse::<u32>() {
                        if Path::new(&format!("/proc/{pid}")).exists() {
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

fn runit_paths() -> RunitPaths {
    let source_root = RUNIT_SOURCE_DIRS
        .iter()
        .map(PathBuf::from)
        .find(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from("/etc/sv"));
    let active_root = RUNIT_ACTIVE_DIRS
        .iter()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .find(|p| p.is_dir())
        .unwrap_or_else(|| {
            if source_root == Path::new("/etc/runit/sv") {
                PathBuf::from("/run/runit/service")
            } else {
                PathBuf::from("/var/service")
            }
        });
    let default_root = PathBuf::from("/etc/runit/runsvdir/default");
    let persistent = if default_root.is_dir() && !same_dir(&active_root, &default_root) {
        Some(default_root.join(SERVICE))
    } else {
        None
    };
    RunitPaths {
        source: source_root.join(SERVICE),
        active: active_root.join(SERVICE),
        persistent,
    }
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn runit_link_paths(paths: &RunitPaths) -> Vec<PathBuf> {
    let mut out = vec![paths.active.clone()];
    if let Some(persistent) = &paths.persistent {
        if persistent != &paths.active {
            out.push(persistent.clone());
        }
    }
    out
}

fn runit_installed(paths: &RunitPaths) -> bool {
    runit_link_paths(paths)
        .iter()
        .any(|p| fs::symlink_metadata(p).is_ok())
}

/// Path to the runit `down` file. When present, runsv keeps supervising the
/// service but does not start it at boot. `sv up` still starts it for the
/// current session and keeps it supervised, leaving the `down` file intact.
fn runit_down_file(paths: &RunitPaths) -> PathBuf {
    paths.source.join("down")
}

fn runit_enabled(paths: &RunitPaths) -> bool {
    runit_installed(paths) && fs::symlink_metadata(runit_down_file(paths)).is_err()
}

fn runit_state() -> (bool, String) {
    let paths = runit_paths();
    if !runit_installed(&paths) {
        return (false, "unknown".into());
    }
    if !has_command("sv") {
        return (false, "unknown".into());
    }
    let active = paths.active.to_string_lossy().to_string();
    let out = run("sv", &["status", active.as_str()]);
    parse_runit_status(out.success, &format!("{}\n{}", out.stdout, out.stderr))
}

fn parse_runit_status(success: bool, text: &str) -> (bool, String) {
    let first = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let state = first.split(':').next().unwrap_or("").trim();
    match state {
        "run" => (true, "run".into()),
        "down" | "finish" | "fail" => (false, "down".into()),
        _ => {
            if text.trim().is_empty() {
                (false, "unknown".into())
            } else if success {
                (true, "run".into())
            } else {
                (false, "down".into())
            }
        }
    }
}

fn openrc_state() -> (bool, String) {
    let out = run("rc-service", &[SERVICE, "status"]);
    let (active, state) =
        parse_openrc_status(out.success, &format!("{}\n{}", out.stdout, out.stderr));
    (active, state.to_string())
}

fn parse_openrc_status(success: bool, text: &str) -> (bool, &'static str) {
    let lower = text.to_ascii_lowercase();
    if lower.contains("crashed") {
        (false, "crashed")
    } else if lower.contains("stopped") || lower.contains("not started") {
        (false, "stopped")
    } else if lower.contains("started") || success {
        (true, "started")
    } else if text.trim().is_empty() {
        (false, "unknown")
    } else {
        (false, "stopped")
    }
}

fn openrc_enabled() -> bool {
    if let Ok(entries) = fs::read_dir("/etc/runlevels") {
        for entry in entries.flatten() {
            if fs::symlink_metadata(entry.path().join(SERVICE)).is_ok() {
                return true;
            }
        }
    }
    false
}

#[derive(Debug)]
struct CmdOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run(program: &str, args: &[&str]) -> CmdOutput {
    match Command::new(program).args(args).output() {
        Ok(out) => CmdOutput {
            success: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        },
        Err(e) => CmdOutput {
            success: false,
            stdout: String::new(),
            stderr: e.to_string(),
        },
    }
}

fn control(ctx: &Ctx, verb: &str) -> Result<String, String> {
    match InitSystem::detect() {
        InitSystem::Systemd => systemd_control(ctx, verb),
        InitSystem::OpenRc => openrc_control(ctx, verb),
        InitSystem::Runit => runit_control(ctx, verb),
        InitSystem::Unknown => Err(
            "не удалось определить систему инициализации (systemd/OpenRC/runit). Управляйте сервисом zapret2 вручную."
                .into(),
        ),
    }
}

fn systemd_control(ctx: &Ctx, verb: &str) -> Result<String, String> {
    ctx.run_sudo("systemctl", &[verb, SERVICE])?;
    Ok(format!("systemctl {verb} {SERVICE}: готово"))
}

fn openrc_control(ctx: &Ctx, verb: &str) -> Result<String, String> {
    match verb {
        "enable" => {
            ctx.run_sudo("rc-update", &["add", SERVICE, "default"])?;
            Ok(format!("rc-update add {SERVICE}: готово"))
        }
        "disable" => {
            ctx.run_sudo("rc-update", &["del", SERVICE])?;
            Ok(format!("rc-update del {SERVICE}: готово"))
        }
        "restart" => {
            let active = openrc_state().0;
            let action = if active { "restart" } else { "start" };
            ctx.run_sudo("rc-service", &[SERVICE, action])?;
            Ok(format!("rc-service {SERVICE} {verb}: готово"))
        }
        _ => {
            ctx.run_sudo("rc-service", &[SERVICE, verb])?;
            Ok(format!("rc-service {SERVICE} {verb}: готово"))
        }
    }
}

fn runit_control(ctx: &Ctx, verb: &str) -> Result<String, String> {
    match verb {
        "enable" => runit_enable(ctx),
        "disable" => runit_disable(ctx),
        "start" => runit_start(ctx),
        "stop" => runit_stop(ctx),
        "restart" => runit_restart(ctx),
        _ => Err(format!("неизвестная команда сервиса: {verb}")),
    }
}

fn runit_set_down(ctx: &Ctx, paths: &RunitPaths, down: bool) -> Result<(), String> {
    let file = runit_down_file(paths);
    let file = file.to_string_lossy().to_string();
    if down {
        ctx.run_sudo("touch", &[file.as_str()])?;
    } else {
        ctx.run_sudo("rm", &["-f", file.as_str()])?;
    }
    Ok(())
}

/// Wait until runsv has picked up the service directory. This is needed
/// before removing the `down` file so that runsv has already read it; otherwise
/// enabling autostart would immediately start the service.
fn runit_wait_supervisor(paths: &RunitPaths, attempts: u32) -> bool {
    let control = paths.active.join("supervise").join("control");
    for attempt in 0..attempts {
        if control.exists() {
            return true;
        }
        if attempt + 1 < attempts {
            thread::sleep(Duration::from_millis(200));
        }
    }
    control.exists()
}

/// Make sure the service is linked into runsvdir, but do not enable autostart
/// as a side effect: runsv must see a `down` file before the symlink appears.
fn runit_ensure_runtime_link(ctx: &Ctx, paths: &RunitPaths) -> Result<(), String> {
    if fs::symlink_metadata(&paths.active).is_ok() {
        return Ok(());
    }
    runit_set_down(ctx, paths, true)?;
    runit_ensure_links(ctx, paths)?;
    let _ = runit_wait_supervisor(paths, 50);
    Ok(())
}

fn runit_enable(ctx: &Ctx) -> Result<String, String> {
    let paths = ensure_runit_service(ctx)?;
    let active_linked = fs::symlink_metadata(&paths.active).is_ok();
    if !active_linked {
        // Stage `down` so creating the symlink does not start the service:
        // enabling autostart must not change the current running state.
        runit_set_down(ctx, &paths, true)?;
    }
    runit_ensure_links(ctx, &paths)?;
    if !active_linked {
        let _ = runit_wait_supervisor(&paths, 50);
    }
    runit_set_down(ctx, &paths, false)?;
    Ok(format!("автозапуск {SERVICE} включён"))
}

fn runit_start(ctx: &Ctx) -> Result<String, String> {
    let paths = ensure_runit_service(ctx)?;
    runit_ensure_runtime_link(ctx, &paths)?;
    sv_with_retry(ctx, "up", &paths.active, 50)?;
    Ok(format!("sv up {}: готово", paths.active.display()))
}

fn runit_stop(ctx: &Ctx) -> Result<String, String> {
    let paths = runit_paths();
    if fs::symlink_metadata(&paths.active).is_err() {
        return Ok(format!("{} не включён в runit", SERVICE));
    }
    sv_with_retry(ctx, "down", &paths.active, 50)?;
    Ok(format!("sv down {}: готово", paths.active.display()))
}

fn runit_restart(ctx: &Ctx) -> Result<String, String> {
    let paths = ensure_runit_service(ctx)?;
    let was_linked = fs::symlink_metadata(&paths.active).is_ok();
    runit_ensure_runtime_link(ctx, &paths)?;
    if was_linked {
        let _ = sv_with_retry(ctx, "down", &paths.active, 10);
    }
    sv_with_retry(ctx, "up", &paths.active, 50)?;
    Ok(format!("sv restart {}: готово", paths.active.display()))
}

fn runit_disable(ctx: &Ctx) -> Result<String, String> {
    let paths = runit_paths();
    if !runit_installed(&paths) {
        return Ok(format!("автозапуск {SERVICE} уже выключен"));
    }
    // A `down` file disables autostart without stopping runsv or the service.
    runit_set_down(ctx, &paths, true)?;
    // Only when the service is stopped is it safe to remove the symlink:
    // removing it from runsvdir stops a running service as a side effect.
    if !runit_state().0 {
        for target in runit_link_paths(&paths) {
            let Ok(meta) = fs::symlink_metadata(&target) else {
                continue;
            };
            if !meta.file_type().is_symlink() && !meta.is_file() {
                return Err(format!(
                    "{} — не символическая ссылка; удалите вручную",
                    target.display()
                ));
            }
            ctx.run_sudo("rm", &["-f", target.to_string_lossy().as_ref()])?;
        }
        runit_set_down(ctx, &paths, false)?;
    }
    Ok(format!("автозапуск {SERVICE} выключен"))
}

fn sv_with_retry(ctx: &Ctx, verb: &str, active: &Path, attempts: u32) -> Result<(), String> {
    if !has_command("sv") {
        return Err("не найдена команда sv (runit)".into());
    }
    let path = active.to_string_lossy().to_string();
    let mut last = String::new();
    for attempt in 0..attempts {
        match ctx.run_sudo("sv", &[verb, path.as_str()]) {
            Ok(_) => return Ok(()),
            Err(e) => {
                last = e;
                if attempt + 1 < attempts {
                    thread::sleep(Duration::from_millis(200));
                }
            }
        }
    }
    Err(last)
}

fn ensure_runit_service(ctx: &Ctx) -> Result<RunitPaths, String> {
    let paths = runit_paths();
    let source = paths.source.to_string_lossy().to_string();
    ctx.run_sudo("mkdir", &["-p", source.as_str()])?;

    let run_script = paths.source.join("run");
    if !run_script.exists() {
        let start_script = ctx.root.join("init.d/sysv/zapret2");
        let content = format!(
            "#!/bin/sh\n{} start\nexec chpst -b zapret2 sleep infinity\n",
            sh_quote(&start_script)
        );
        ctx.write_file(&run_script, &content)?;
        ctx.run_sudo("chmod", &["755", run_script.to_string_lossy().as_ref()])?;
    }
    let finish_script = paths.source.join("finish");
    if !finish_script.exists() {
        let stop_script = ctx.root.join("init.d/sysv/zapret2");
        let content = format!("#!/bin/sh\n{} stop\n", sh_quote(&stop_script));
        ctx.write_file(&finish_script, &content)?;
        ctx.run_sudo("chmod", &["755", finish_script.to_string_lossy().as_ref()])?;
    }

    if has_command("svlogd") {
        let log_dir = paths.source.join("log");
        let log_run = log_dir.join("run");
        if !log_run.exists() {
            ctx.run_sudo(
                "mkdir",
                &["-p", log_dir.to_string_lossy().as_ref(), "/var/log/zapret2"],
            )?;
            let content = "#!/bin/sh\numask 022\nexec svlogd -tt /var/log/zapret2\n";
            ctx.write_file(&log_run, content)?;
            ctx.run_sudo("chmod", &["755", log_run.to_string_lossy().as_ref()])?;
        }
    }

    Ok(paths)
}

fn runit_ensure_links(ctx: &Ctx, paths: &RunitPaths) -> Result<(), String> {
    let source = paths.source.to_string_lossy().to_string();
    for target in runit_link_paths(paths) {
        if fs::symlink_metadata(&target).is_ok() {
            continue;
        }
        if let Some(parent) = target.parent() {
            ctx.run_sudo("mkdir", &["-p", parent.to_string_lossy().as_ref()])?;
        }
        ctx.run_sudo(
            "ln",
            &["-s", source.as_str(), target.to_string_lossy().as_ref()],
        )?;
    }
    Ok(())
}

fn sh_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

pub fn start(ctx: &Ctx) -> Result<String, String> {
    control(ctx, "start")
}
pub fn stop(ctx: &Ctx) -> Result<String, String> {
    control(ctx, "stop")
}
pub fn restart(ctx: &Ctx) -> Result<String, String> {
    control(ctx, "restart")
}
pub fn enable(ctx: &Ctx) -> Result<String, String> {
    control(ctx, "enable")
}
pub fn disable(ctx: &Ctx) -> Result<String, String> {
    control(ctx, "disable")
}

/// Enable autostart and restart the service after zapret2 installation/update.
pub fn enable_and_restart(ctx: &Ctx, log: &mut dyn FnMut(String)) -> Result<(), String> {
    match InitSystem::detect() {
        InitSystem::Systemd => {
            ctx.stream("systemctl", &["enable", SERVICE], None, true, log)?;
            ctx.stream("systemctl", &["restart", SERVICE], None, true, log)?;
        }
        InitSystem::OpenRc => {
            if !openrc_enabled() {
                ctx.stream("rc-update", &["add", SERVICE, "default"], None, true, log)?;
            }
            let active = openrc_state().0;
            let action = if active { "restart" } else { "start" };
            ctx.stream("rc-service", &[SERVICE, action], None, true, log)?;
        }
        InitSystem::Runit => {
            let paths = ensure_runit_service(ctx)?;
            log(format!(
                "runit: сервисный каталог {}",
                paths.source.display()
            ));
            let was_linked = fs::symlink_metadata(&paths.active).is_ok();
            runit_ensure_links(ctx, &paths)?;
            // Install/update explicitly enables autostart.
            runit_set_down(ctx, &paths, false)?;
            if was_linked {
                let _ = sv_with_retry(ctx, "down", &paths.active, 10);
            }
            sv_with_retry(ctx, "up", &paths.active, 50)?;
            log(format!("runit: {SERVICE} запущен"));
        }
        InitSystem::Unknown => {
            return Err(
                "не удалось определить систему инициализации (systemd/OpenRC/runit)".into(),
            );
        }
    }
    Ok(())
}

/// Read service logs for the detected init system.
pub fn logs(lines: usize) -> Result<Vec<String>, String> {
    match InitSystem::detect() {
        InitSystem::Systemd => systemd_logs(lines),
        InitSystem::Runit => runit_logs(lines),
        InitSystem::OpenRc | InitSystem::Unknown => syslog_logs(lines),
    }
}

fn systemd_logs(lines: usize) -> Result<Vec<String>, String> {
    let count = lines.to_string();
    let out = Command::new("journalctl")
        .args([
            "-u",
            SERVICE,
            "-n",
            count.as_str(),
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

fn runit_logs(lines: usize) -> Result<Vec<String>, String> {
    match fs::read_to_string(RUNIT_LOG_FILE) {
        Ok(text) => Ok(tail_lines(&text, lines)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => syslog_logs(lines),
        Err(e) => Err(format!("{RUNIT_LOG_FILE}: {e}")),
    }
}

fn syslog_logs(lines: usize) -> Result<Vec<String>, String> {
    for path in [
        "/var/log/messages",
        "/var/log/syslog",
        "/var/log/system.log",
    ] {
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        let filtered: Vec<String> = text
            .lines()
            .filter(|line| {
                let lower = line.to_ascii_lowercase();
                lower.contains("zapret") || lower.contains("nfqws")
            })
            .map(str::to_string)
            .collect();
        if !filtered.is_empty() {
            return Ok(tail_lines(&filtered.join("\n"), lines));
        }
    }
    Ok(Vec::new())
}

fn tail_lines(text: &str, lines: usize) -> Vec<String> {
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].iter().map(|l| (*l).to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openrc_status_parser_handles_started_and_stopped() {
        assert_eq!(
            parse_openrc_status(true, " * status: started"),
            (true, "started")
        );
        assert_eq!(
            parse_openrc_status(false, " * status: stopped"),
            (false, "stopped")
        );
        assert_eq!(
            parse_openrc_status(false, " * status: crashed"),
            (false, "crashed")
        );
        assert_eq!(parse_openrc_status(false, ""), (false, "unknown"));
        assert_eq!(
            parse_openrc_status(true, "warning: started"),
            (true, "started")
        );
        assert_eq!(
            parse_openrc_status(false, "not started"),
            (false, "stopped")
        );
    }

    #[test]
    fn runit_status_parser_handles_run_and_down() {
        assert_eq!(
            parse_runit_status(
                true,
                "run: /var/service/zapret2: (pid 42) 5s; run: log: (pid 41) 5s"
            ),
            (true, "run".to_string())
        );
        assert_eq!(
            parse_runit_status(false, "down: /var/service/zapret2: 2s, normally up"),
            (false, "down".to_string())
        );
        assert_eq!(
            parse_runit_status(false, ""),
            (false, "unknown".to_string())
        );
    }

    #[test]
    fn command_hints_match_manager() {
        assert_eq!(
            InitSystem::Systemd.command_hint("start"),
            "systemctl start zapret2"
        );
        assert_eq!(
            InitSystem::OpenRc.command_hint("restart"),
            "rc-service zapret2 restart"
        );
        assert_eq!(
            InitSystem::OpenRc.command_hint("enable"),
            "rc-update add zapret2"
        );
        assert!(InitSystem::Runit
            .command_hint("start")
            .starts_with("sv up "));
        assert_eq!(InitSystem::Runit.logs_hint(), "/var/log/zapret2/current");
    }

    #[test]
    fn tail_lines_returns_last_lines() {
        assert_eq!(
            tail_lines("a\nb\nc\nd", 2),
            vec!["c".to_string(), "d".to_string()]
        );
        assert_eq!(
            tail_lines("a\nb", 10),
            vec!["a".to_string(), "b".to_string()]
        );
        assert!(tail_lines("", 3).is_empty());
    }
}
