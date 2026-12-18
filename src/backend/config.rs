//! Parsing and editing of zapret2's `config` file.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::{timestamp, Ctx};

#[derive(Clone, Debug)]
pub struct ParsedConfig {
    pub enabled: bool,
    pub fwtype: String,
    pub mode_filter: String,
    pub opt: String,
    pub opt_rules: usize,
}

impl Default for ParsedConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fwtype: "—".into(),
            mode_filter: "—".into(),
            opt: String::new(),
            opt_rules: 0,
        }
    }
}

pub fn read(ctx: &Ctx) -> Result<(String, ParsedConfig), String> {
    let path = ctx.config_path();
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("не удалось прочитать {}: {e}", path.display()))?;
    let parsed = parse(&raw);
    Ok((raw, parsed))
}

pub fn parse(raw: &str) -> ParsedConfig {
    let opt = opt_block(raw).unwrap_or_default();
    ParsedConfig {
        enabled: get_var(raw, "NFQWS2_ENABLE").as_deref() == Some("1"),
        fwtype: get_var(raw, "FWTYPE").unwrap_or_else(|| "auto".into()),
        mode_filter: get_var(raw, "MODE_FILTER").unwrap_or_else(|| "none".into()),
        opt_rules: opt.lines().filter(|l| l.contains("--filter-")).count(),
        opt,
    }
}

/// Value of an uncommented `KEY=value` line.
pub fn get_var(raw: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    for line in raw.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix(&prefix) {
            return Some(rest.trim().trim_matches('"').to_string());
        }
    }
    None
}

/// Replace (or append) a `KEY=value` line, also uncommenting `#KEY=...`.
pub fn set_var(raw: &str, key: &str, value: &str) -> String {
    let plain = format!("{key}=");
    let commented = format!("#{key}=");
    let mut out: Vec<String> = Vec::new();
    let mut replaced = false;
    for line in raw.lines() {
        let t = line.trim_start();
        if !replaced && (t.starts_with(&plain) || t.starts_with(&commented)) {
            out.push(format!("{key}={value}"));
            replaced = true;
        } else {
            out.push(line.to_string());
        }
    }
    if !replaced {
        out.push(format!("{key}={value}"));
    }
    join_preserving_final_newline(raw, out)
}

/// Contents of the multi-line `NFQWS2_OPT="..."` block (without quotes).
pub fn opt_block(raw: &str) -> Option<String> {
    let mut lines = raw.lines().peekable();
    while let Some(line) = lines.next() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("NFQWS2_OPT=\"") else {
            continue;
        };
        let rest = rest.trim_end();
        if rest.ends_with('"') {
            return Some(rest.trim_end_matches('"').to_string());
        }
        let mut buf: Vec<String> = Vec::new();
        if !rest.is_empty() {
            buf.push(rest.to_string());
        }
        for inner in lines.by_ref() {
            if inner.trim() == "\"" {
                break;
            }
            buf.push(inner.to_string());
        }
        return Some(buf.join("\n"));
    }
    None
}

/// Replace the `NFQWS2_OPT` block. Appends one if missing.
pub fn set_opt(raw: &str, opt: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut lines = raw.lines().peekable();
    let mut replaced = false;
    while let Some(line) = lines.next() {
        let t = line.trim_start();
        if !replaced && t.starts_with("NFQWS2_OPT=\"") {
            let rest = t.trim_start_matches("NFQWS2_OPT=\"").trim_end().to_string();
            out.push("NFQWS2_OPT=\"".to_string());
            for l in opt.lines() {
                out.push(l.to_string());
            }
            out.push("\"".to_string());
            if rest.ends_with('"') {
                // single-line form, nothing else to skip
            } else {
                for inner in lines.by_ref() {
                    if inner.trim() == "\"" {
                        break;
                    }
                }
            }
            replaced = true;
        } else {
            out.push(line.to_string());
        }
    }
    if !replaced {
        out.push(String::new());
        out.push("NFQWS2_OPT=\"".to_string());
        for l in opt.lines() {
            out.push(l.to_string());
        }
        out.push("\"".to_string());
    }
    join_preserving_final_newline(raw, out)
}

fn join_preserving_final_newline(raw: &str, lines: Vec<String>) -> String {
    let mut s = lines.join("\n");
    if raw.ends_with('\n') || !raw.is_empty() {
        s.push('\n');
    }
    s
}

/// Rewrite config, creating a timestamped backup first.
pub fn save(ctx: &Ctx, old_raw: &str, new_raw: &str) -> Result<Option<PathBuf>, String> {
    let backup = if old_raw.is_empty() {
        None
    } else {
        let path = ctx
            .root
            .join(format!("config.zapret2-tui.{}.bak", timestamp()));
        ctx.write_file(&path, old_raw)?;
        Some(path)
    };
    ctx.write_file(&ctx.config_path(), new_raw)?;
    Ok(backup)
}

/// Split a strategy string into argv, honoring simple quotes.
pub fn split_args(opt: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in opt.chars() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else {
                    cur.push(c);
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                c if c.is_whitespace() => {
                    if !cur.is_empty() {
                        args.push(std::mem::take(&mut cur));
                    }
                }
                _ => cur.push(c),
            },
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

/// Validate the strategy with `nfqws2 --dry-run`.
pub fn validate(ctx: &Ctx, opt: &str) -> Result<(), String> {
    let bin = ctx.nfqws_bin();
    if !bin.is_file() {
        return Ok(());
    }
    // Hostlist markers are substituted by init scripts; drop them for dry-run.
    let cleaned = opt
        .replace("<HOSTLIST_NOAUTO>", "")
        .replace("<HOSTLIST>", "");
    let mut args: Vec<String> = vec!["--dry-run".into(), "--qnum=300".into()];
    // The init script always adds the bundled Lua libraries before NFQWS2_OPT.
    for name in ["zapret-lib.lua", "zapret-antidpi.lua", "zapret-auto.lua"] {
        let path = ctx.root.join("lua").join(name);
        if path.is_file() {
            args.push(format!("--lua-init=@{}", path.display()));
        }
    }
    args.extend(split_args(&cleaned));
    let out = Command::new(&bin)
        .args(&args)
        .output()
        .map_err(|e| format!("не удалось запустить nfqws2: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let text = format!(
        "{}{}",
        stdout.trim(),
        if stderr.trim().is_empty() {
            String::new()
        } else {
            format!("\n{}", stderr.trim())
        }
    );
    Err(truncate(&text, 600))
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max).collect();
        format!("{t}…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW: &str = "# header\nNFQWS2_ENABLE=0\n#FWTYPE=iptables\nNFQWS2_OPT=\"\n--foo --bar\n--baz\n\"\nMODE_FILTER=none\n";

    #[test]
    fn parses_vars_and_block() {
        let p = parse(RAW);
        assert!(!p.enabled);
        assert_eq!(p.fwtype, "auto"); // commented-out value is ignored
        assert_eq!(p.mode_filter, "none");
        assert_eq!(p.opt, "--foo --bar\n--baz");
        assert_eq!(p.opt_rules, 0);
    }

    #[test]
    fn sets_existing_and_commented_vars() {
        let out = set_var(RAW, "NFQWS2_ENABLE", "1");
        assert!(out.contains("\nNFQWS2_ENABLE=1\n"));
        assert!(!out.contains("NFQWS2_ENABLE=0"));
        let out = set_var(&out, "FWTYPE", "nftables");
        assert!(out.contains("\nFWTYPE=nftables\n"));
        assert!(!out.contains("#FWTYPE"));
    }

    #[test]
    fn appends_missing_var() {
        let out = set_var(RAW, "NEW_VAR", "x");
        assert!(out.trim_end().ends_with("NEW_VAR=x"));
    }

    #[test]
    fn replaces_opt_block() {
        let out = set_opt(RAW, "--new1\n--new2");
        assert!(out.contains("NFQWS2_OPT=\"\n--new1\n--new2\n\""));
        assert!(!out.contains("--foo"));
        assert!(out.contains("MODE_FILTER=none"));
        assert_eq!(opt_block(&out).unwrap(), "--new1\n--new2");
    }

    #[test]
    fn appends_opt_block_when_missing() {
        let out = set_opt("FOO=1\n", "--x");
        assert!(out.contains("NFQWS2_OPT=\"\n--x\n\""));
        assert_eq!(opt_block(&out).unwrap(), "--x");
    }

    #[test]
    fn splits_quoted_args() {
        let args = split_args("--a=1 --b=\"hello world\" --c 'x y'");
        assert_eq!(args, vec!["--a=1", "--b=hello world", "--c", "x y"]);
    }
}
