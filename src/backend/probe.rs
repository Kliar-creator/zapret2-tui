//! Simple connectivity checks through curl.

use std::process::Command;

#[derive(Clone, Debug)]
pub struct Target {
    pub name: &'static str,
    pub url: &'static str,
    pub note: &'static str,
}

#[derive(Clone, Debug)]
pub struct ProbeResult {
    pub code: String,
    pub time_ms: u128,
    pub ok: bool,
    pub error: Option<String>,
}

pub fn targets() -> Vec<Target> {
    vec![
        Target {
            name: "Discord",
            url: "https://discord.com/",
            note: "сайт Discord",
        },
        Target {
            name: "YouTube",
            url: "https://www.youtube.com/",
            note: "сайт YouTube",
        },
        Target {
            name: "Google",
            url: "https://www.google.com/generate_204",
            note: "ожидается 204",
        },
        Target {
            name: "Cloudflare",
            url: "https://www.cloudflare.com/cdn-cgi/trace",
            note: "Cloudflare trace",
        },
        Target {
            name: "Twitch",
            url: "https://www.twitch.tv/",
            note: "сайт Twitch",
        },
    ]
}

pub fn probe(url: &str) -> ProbeResult {
    let out = Command::new("curl")
        .args([
            "-sS",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code} %{time_total}",
            "--connect-timeout",
            "5",
            "--max-time",
            "9",
            url,
        ])
        .output();

    match out {
        Err(e) => ProbeResult {
            code: "—".into(),
            time_ms: 0,
            ok: false,
            error: Some(format!("curl: {e}")),
        },
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let mut parts = stdout.split_whitespace();
            let code = parts.next().unwrap_or("000").to_string();
            let time: f64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let ok = out.status.success() && (code.starts_with('2') || code.starts_with('3'));
            let error = if ok {
                None
            } else {
                let e = stderr.trim();
                Some(if e.is_empty() {
                    format!("HTTP {code}")
                } else {
                    e.lines().last().unwrap_or(e).to_string()
                })
            };
            ProbeResult {
                code,
                time_ms: (time * 1000.0) as u128,
                ok,
                error,
            }
        }
    }
}
