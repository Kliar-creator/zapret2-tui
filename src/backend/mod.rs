//! Backend: everything that touches the system.

pub mod config;
pub mod net;
pub mod presets;
pub mod probe;
pub mod service;

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_ROOT: &str = "/opt/zapret2";
pub const SERVICE: &str = "zapret2";
pub const REPO_URL: &str = "https://github.com/bol-van/zapret2";

/// Shared context (installation paths + privileges).
#[derive(Clone, Debug)]
pub struct Ctx {
    pub root: PathBuf,
    pub is_root: bool,
}

impl Ctx {
    pub fn new() -> Self {
        let root = env::var_os("ZAPRET2_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DEFAULT_ROOT));
        Self {
            root,
            is_root: is_root(),
        }
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join("config")
    }

    pub fn nfqws_bin(&self) -> PathBuf {
        self.root.join("nfq2").join("nfqws2")
    }

    pub fn ipset_dir(&self) -> PathBuf {
        self.root.join("ipset")
    }

    pub fn bin_exists(&self) -> bool {
        self.nfqws_bin().is_file()
    }

    pub fn installed(&self) -> bool {
        self.config_path().is_file() && self.bin_exists()
    }

    /// Run a command that needs root, capturing output. Uses cached sudo.
    pub fn run_sudo(&self, program: &str, args: &[&str]) -> Result<Output, String> {
        run_command(program, args, true, self.is_root, None)
    }

    /// Run a command that needs root and may prompt on the terminal.
    /// The caller must restore the terminal before calling this.
    pub fn run_interactive(
        &self,
        program: &str,
        args: &[String],
        cwd: Option<&Path>,
        need_root: bool,
    ) -> Result<i32, String> {
        let mut cmd = if need_root && !self.is_root {
            let mut c = Command::new("sudo");
            c.arg(program).args(args);
            c
        } else {
            let mut c = Command::new(program);
            c.args(args);
            c
        };
        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }
        cmd.stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
        let status = cmd
            .status()
            .map_err(|e| format!("не удалось запустить {program}: {e}"))?;
        Ok(status.code().unwrap_or(-1))
    }

    /// Stream a command's stdout+stderr, line by line.
    pub fn stream(
        &self,
        program: &str,
        args: &[&str],
        cwd: Option<&Path>,
        need_root: bool,
        log: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        self.stream_impl(program, args, cwd, need_root, None, log)
    }

    /// Like `stream`, but feeds `input` to the command's stdin first.
    pub fn stream_with_input(
        &self,
        program: &str,
        args: &[&str],
        input: &str,
        cwd: Option<&Path>,
        need_root: bool,
        log: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        self.stream_impl(program, args, cwd, need_root, Some(input), log)
    }

    fn stream_impl(
        &self,
        program: &str,
        args: &[&str],
        cwd: Option<&Path>,
        need_root: bool,
        input: Option<&str>,
        log: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        let mut cmd = if need_root && !self.is_root {
            let mut c = Command::new("sudo");
            c.arg("-n").arg(program).args(args);
            c
        } else {
            let mut c = Command::new(program);
            c.args(args);
            c
        };
        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }
        cmd.stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("не удалось запустить {program}: {e}"))?;

        if let Some(data) = input {
            if let Some(mut stdin) = child.stdin.take() {
                stdin
                    .write_all(data.as_bytes())
                    .map_err(|e| format!("не удалось передать данные в {program}: {e}"))?;
            }
        }

        let (tx, rx) = mpsc::channel::<String>();
        if let Some(out) = child.stdout.take() {
            spawn_reader(out, tx.clone());
        }
        if let Some(err) = child.stderr.take() {
            spawn_reader(err, tx.clone());
        }
        drop(tx);
        for line in rx {
            log(line);
        }
        let status = child
            .wait()
            .map_err(|e| format!("ошибка ожидания {program}: {e}"))?;
        if !status.success() {
            return Err(format!(
                "{program} завершился с кодом {}",
                status.code().unwrap_or(-1)
            ));
        }
        Ok(())
    }

    /// Write a file that may be owned by root. Uses `sudo -n` when necessary.
    pub fn write_file(&self, path: &Path, content: &str) -> Result<(), String> {
        if self.is_root {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("не удалось создать {}: {e}", parent.display()))?;
            }
            return fs::write(path, content)
                .map_err(|e| format!("не удалось записать {}: {e}", path.display()));
        }

        // Non-root: go through sudo tee (non-interactive, cached credentials only).
        let mut child = Command::new("sudo")
            .arg("-n")
            .arg("tee")
            .arg(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("не удалось запустить sudo: {e}"))?;
        if let Some(stdin) = child.stdin.as_mut() {
            stdin
                .write_all(content.as_bytes())
                .map_err(|e| format!("не удалось передать данные: {e}"))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("ошибка записи {}: {e}", path.display()))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            if err.contains("password is required") || err.contains("sudo") {
                return Err(
                    "нужны права root (нет кэша sudo). Запустите TUI через: sudo zapret2-tui"
                        .into(),
                );
            }
            return Err(format!(
                "не удалось записать {}: {}",
                path.display(),
                err.trim()
            ));
        }
        Ok(())
    }
}

pub fn is_root() -> bool {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).map(str::to_string))
        })
        .map(|uid| uid == "0")
        .unwrap_or(false)
}

fn run_command(
    program: &str,
    args: &[&str],
    need_root: bool,
    is_root_user: bool,
    cwd: Option<&Path>,
) -> Result<Output, String> {
    let mut cmd = if need_root && !is_root_user {
        let mut c = Command::new("sudo");
        c.arg("-n").arg(program).args(args);
        c
    } else {
        let mut c = Command::new(program);
        c.args(args);
        c
    };
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    cmd.stdin(Stdio::null());
    let out = cmd
        .output()
        .map_err(|e| format!("не удалось запустить {program}: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        if err.contains("password is required") {
            return Err(
                "нужны права root (нет кэша sudo). Запустите TUI через: sudo zapret2-tui".into(),
            );
        }
        return Err(if err.is_empty() {
            format!(
                "{program} завершился с кодом {}",
                out.status.code().unwrap_or(-1)
            )
        } else {
            err.to_string()
        });
    }
    Ok(out)
}

fn spawn_reader<R: Read + Send + 'static>(reader: R, tx: mpsc::Sender<String>) {
    std::thread::spawn(move || {
        let buf = BufReader::new(reader);
        for line in buf.lines() {
            match line {
                Ok(line) => {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
}

/// A hostlist file inside `<root>/ipset`.
#[derive(Clone, Debug)]
pub struct HostFile {
    pub path: PathBuf,
    pub name: String,
    pub domains: usize,
}

pub fn hostlists(ctx: &Ctx) -> Vec<HostFile> {
    let mut out = Vec::new();
    let Ok(dir) = fs::read_dir(ctx.ipset_dir()) else {
        return out;
    };
    for entry in dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("txt") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let domains = text
            .lines()
            .filter(|l| {
                let l = l.trim();
                !l.is_empty() && !l.starts_with('#')
            })
            .count();
        out.push(HostFile {
            name: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string(),
            path,
            domains,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn read_hostlist(path: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("не удалось прочитать {}: {e}", path.display()))?;
    Ok(text
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                None
            } else {
                Some(l.to_string())
            }
        })
        .collect())
}

pub fn valid_domain(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || s.len() > 253 {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '*' | '/'))
}

/// Append a domain to a hostlist (idempotent).
pub fn append_domain(ctx: &Ctx, path: &Path, domain: &str) -> Result<usize, String> {
    let domain = domain.trim();
    if !valid_domain(domain) {
        return Err("некорректный домен".into());
    }
    let text = fs::read_to_string(path).unwrap_or_default();
    if text.lines().any(|l| l.trim() == domain) {
        return Err(format!("{domain} уже есть в списке"));
    }
    let mut new_text = text;
    if !new_text.is_empty() && !new_text.ends_with('\n') {
        new_text.push('\n');
    }
    new_text.push_str(domain);
    new_text.push('\n');
    ctx.write_file(path, &new_text)?;
    Ok(read_hostlist(path).map(|v| v.len()).unwrap_or(0))
}

/// Resolve the editor: an explicit preference first, then $VISUAL/$EDITOR,
/// then the first available editor.
pub fn editor_with(preferred: Option<&str>) -> String {
    let candidate = preferred
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            env::var("VISUAL")
                .or_else(|_| env::var("EDITOR"))
                .ok()
                .filter(|s| !s.trim().is_empty())
        });
    if let Some(candidate) = candidate {
        let first = candidate.split_whitespace().next().unwrap_or(&candidate);
        if has_command(first) {
            return candidate;
        }
    }
    for name in ["nano", "micro", "vim", "vi"] {
        if has_command(name) {
            return name.to_string();
        }
    }
    "vi".to_string()
}

/// Install or update zapret2. Must run as root. Streams progress to `log`.
pub fn install_or_update(
    ctx: &Ctx,
    update_only: bool,
    log: &mut dyn FnMut(String),
) -> Result<String, String> {
    if !ctx.is_root {
        return Err(
            "установка и обновление требуют root. Запустите TUI через: sudo zapret2-tui".into(),
        );
    }
    if service::manager() == service::InitSystem::Unknown {
        return Err(
            "не удалось определить систему инициализации (systemd/OpenRC/runit). Установите zapret2 вручную."
                .into(),
        );
    }
    if ctx.root.join(".git").is_dir() {
        log(format!("== обновление {} ==", ctx.root.display()));
        ctx.stream(
            "git",
            &[
                "-C",
                ctx.root.to_str().unwrap_or(DEFAULT_ROOT),
                "fetch",
                "--depth",
                "1",
                "origin",
                "master",
            ],
            None,
            false,
            log,
        )?;
        ctx.stream(
            "git",
            &[
                "-C",
                ctx.root.to_str().unwrap_or(DEFAULT_ROOT),
                "reset",
                "--hard",
                "origin/master",
            ],
            None,
            false,
            log,
        )?;
    } else if ctx.root.exists() {
        let non_empty = fs::read_dir(&ctx.root)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false);
        if non_empty {
            return Err(format!(
                "{} существует, но это не git-репозиторий. Уберите каталог вручную.",
                ctx.root.display()
            ));
        }
        clone_repo(ctx, log)?;
    } else {
        if let Some(parent) = ctx.root.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("не удалось создать {}: {e}", parent.display()))?;
        }
        clone_repo(ctx, log)?;
    }

    log("== проверка зависимостей ==".into());
    ensure_deps(ctx, log);
    let manager = service::manager();
    log(if update_only {
        format!("== пересборка (init: {}) ==", manager.name())
    } else {
        format!("== сборка (init: {}) ==", manager.name())
    });
    let root = ctx.root.to_str().unwrap_or(DEFAULT_ROOT);
    let make_target = if manager == service::InitSystem::Systemd {
        "systemd"
    } else {
        "all"
    };
    ctx.stream("make", &["-C", root, make_target], None, false, log)?;

    // Make sure the config exists and is enabled before install_easy.sh reads it.
    let cfg = ctx.config_path();
    if !cfg.exists() {
        let def = ctx.root.join("config.default");
        let text = fs::read_to_string(&def).map_err(|e| format!("нет {}: {e}", def.display()))?;
        fs::write(&cfg, text).map_err(|e| format!("не удалось создать config: {e}"))?;
    }
    let raw = fs::read_to_string(&cfg).map_err(|e| format!("не удалось прочитать config: {e}"))?;
    let raw = config::set_var(&raw, "NFQWS2_ENABLE", "1");
    let raw = if has_command("nft") {
        config::set_var(&raw, "FWTYPE", "nftables")
    } else {
        config::set_var(&raw, "FWTYPE", "iptables")
    };
    fs::write(&cfg, raw).map_err(|e| format!("не удалось записать config: {e}"))?;

    if manager == service::InitSystem::Runit && service::status().active {
        log("== остановка текущего runit-сервиса ==".into());
        let _ = service::stop(ctx);
    }

    if !update_only {
        log("== install_easy.sh (неинтерактивно, значения из config) ==".into());
        if manager == service::InitSystem::Runit {
            // Upstream's installer treats runit as an unknown init system and
            // asks whether to continue with a "linux" install. Answer yes once;
            // the runit service itself is installed below.
            ctx.stream_with_input("./install_easy.sh", &[], "y\n", Some(&ctx.root), true, log)?;
        } else {
            ctx.stream("./install_easy.sh", &[], Some(&ctx.root), true, log)?;
        }
    }
    log(format!(
        "== включение и запуск сервиса zapret2 ({}) ==",
        manager.name()
    ));
    service::enable_and_restart(ctx, log)?;
    Ok("zapret2 установлен и сервис запущен".into())
}

fn clone_repo(ctx: &Ctx, log: &mut dyn FnMut(String)) -> Result<(), String> {
    log(format!("== клонирование {REPO_URL} =="));
    let root = ctx.root.to_str().unwrap_or(DEFAULT_ROOT);
    ctx.stream(
        "git",
        &["clone", "--depth", "1", REPO_URL, root],
        None,
        false,
        log,
    )
}

fn ensure_deps(ctx: &Ctx, log: &mut dyn FnMut(String)) {
    for tool in ["git", "make", "gcc"] {
        if !has_command(tool) {
            log(format!(
                "ВНИМАНИЕ: не найден {tool}. Установите его пакетным менеджером."
            ));
        }
    }
    if lookup_tool().is_none() {
        log(
            "ВНИМАНИЕ: для blockcheck2.sh нужен nslookup или host (bind / dnsutils / bind-utils / bind-tools)."
                .into(),
        );
    }
    if !has_lib("libnetfilter_queue") {
        if has_command("pacman") {
            log("== pacman: libnetfilter_queue ==".into());
            if ctx
                .stream(
                    "pacman",
                    &["-S", "--needed", "--noconfirm", "libnetfilter_queue"],
                    None,
                    true,
                    log,
                )
                .is_err()
            {
                log("ВНИМАНИЕ: не удалось установить libnetfilter_queue автоматически.".into());
            }
        } else if has_command("apk") {
            log("== apk: libnetfilter_queue-dev ==".into());
            if ctx
                .stream(
                    "apk",
                    &["add", "--no-cache", "libnetfilter_queue-dev"],
                    None,
                    true,
                    log,
                )
                .is_err()
            {
                log("ВНИМАНИЕ: не удалось установить libnetfilter_queue-dev автоматически.".into());
            }
        } else if has_command("xbps-install") {
            log("== xbps: libnetfilter_queue-devel ==".into());
            if ctx
                .stream(
                    "xbps-install",
                    &["-Sy", "libnetfilter_queue-devel"],
                    None,
                    true,
                    log,
                )
                .is_err()
            {
                log(
                    "ВНИМАНИЕ: не удалось установить libnetfilter_queue-devel автоматически."
                        .into(),
                );
            }
        }
    }
}

fn has_command(name: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {name} >/dev/null 2>&1"))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// DNS lookup utility required by `blockcheck2.sh` (`nslookup` or `host`).
pub fn lookup_tool() -> Option<&'static str> {
    ["nslookup", "host"]
        .into_iter()
        .find(|name| has_command(name))
}

/// Shell command that installs a DNS lookup utility (bind/dnsutils).
pub fn lookup_install_command() -> Option<&'static str> {
    if has_command("pacman") {
        Some("pacman -S --needed --noconfirm bind")
    } else if has_command("apt-get") {
        Some("apt-get update && (apt-get install -y bind9-dnsutils || apt-get install -y dnsutils)")
    } else if has_command("dnf") {
        Some("dnf install -y bind-utils")
    } else if has_command("yum") {
        Some("yum install -y bind-utils")
    } else if has_command("zypper") {
        Some("zypper --non-interactive install bind-utils")
    } else if has_command("apk") {
        Some("apk add --no-cache bind-tools")
    } else if has_command("xbps-install") {
        Some("xbps-install -Sy bind-utils")
    } else {
        None
    }
}

fn has_lib(name: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!(
            "ldconfig -p 2>/dev/null | grep -q {name} || ls /usr/lib/{name}* /lib/{name}* /usr/lib/*-linux-gnu/{name}* >/dev/null 2>&1"
        ))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Short git commit of the zapret2 checkout, if present.
pub fn repo_commit(ctx: &Ctx) -> Option<String> {
    if !ctx.root.join(".git").exists() {
        return None;
    }
    let out = Command::new("git")
        .args([
            "-C",
            ctx.root.to_str().unwrap_or(DEFAULT_ROOT),
            "rev-parse",
            "--short",
            "HEAD",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let rev = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if rev.is_empty() {
        None
    } else {
        Some(rev)
    }
}

/// Human readable timestamp suffix.
pub fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
