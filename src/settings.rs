//! User settings persisted in `~/.config/zapret2-tui/settings.conf`.

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::i18n::{self, Lang};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditorPref {
    Auto,
    Nano,
    Vim,
    Micro,
}

impl EditorPref {
    pub fn label(self) -> &'static str {
        match self {
            EditorPref::Auto => i18n::tr("Авто ($EDITOR)", "Auto ($EDITOR)"),
            EditorPref::Nano => "nano",
            EditorPref::Vim => "vim",
            EditorPref::Micro => "micro",
        }
    }

    pub fn next(self) -> Self {
        match self {
            EditorPref::Auto => EditorPref::Nano,
            EditorPref::Nano => EditorPref::Vim,
            EditorPref::Vim => EditorPref::Micro,
            EditorPref::Micro => EditorPref::Auto,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            EditorPref::Auto => EditorPref::Micro,
            EditorPref::Nano => EditorPref::Auto,
            EditorPref::Vim => EditorPref::Nano,
            EditorPref::Micro => EditorPref::Vim,
        }
    }

    fn code(self) -> &'static str {
        match self {
            EditorPref::Auto => "auto",
            EditorPref::Nano => "nano",
            EditorPref::Vim => "vim",
            EditorPref::Micro => "micro",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(EditorPref::Auto),
            "nano" => Some(EditorPref::Nano),
            "vim" => Some(EditorPref::Vim),
            "micro" => Some(EditorPref::Micro),
            _ => None,
        }
    }

    pub fn command(self) -> Option<&'static str> {
        match self {
            EditorPref::Auto => None,
            EditorPref::Nano => Some("nano"),
            EditorPref::Vim => Some("vim"),
            EditorPref::Micro => Some("micro"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DnsMode {
    System,
    Quad9,
    Cloudflare,
    Google,
}

impl DnsMode {
    pub fn label(self) -> &'static str {
        match self {
            DnsMode::System => i18n::tr("Системный", "System"),
            DnsMode::Quad9 => "Quad9",
            DnsMode::Cloudflare => "Cloudflare",
            DnsMode::Google => "Google",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DnsMode::System => DnsMode::Quad9,
            DnsMode::Quad9 => DnsMode::Cloudflare,
            DnsMode::Cloudflare => DnsMode::Google,
            DnsMode::Google => DnsMode::System,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            DnsMode::System => DnsMode::Google,
            DnsMode::Quad9 => DnsMode::System,
            DnsMode::Cloudflare => DnsMode::Quad9,
            DnsMode::Google => DnsMode::Cloudflare,
        }
    }

    /// `None` means "restore DHCP/system DNS".
    pub fn servers(self) -> Option<&'static [&'static str]> {
        match self {
            DnsMode::System => None,
            DnsMode::Quad9 => Some(&["9.9.9.9", "149.112.112.112"]),
            DnsMode::Cloudflare => Some(&["1.1.1.1", "1.0.0.1"]),
            DnsMode::Google => Some(&["8.8.8.8", "8.8.4.4"]),
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            DnsMode::System => i18n::tr(
                "DNS от DHCP/NetworkManager. Если YouTube/Discord не открываются — проверьте DNS-серверы.",
                "DNS from DHCP/NetworkManager. If YouTube/Discord fail, check the DNS servers.",
            ),
            DnsMode::Quad9 => i18n::tr(
                "Quad9 (9.9.9.9) — хороший выбор, если провайдер подменяет ответы Google/Cloudflare.",
                "Quad9 (9.9.9.9) — a good choice when the ISP poisons Google/Cloudflare answers.",
            ),
            DnsMode::Cloudflare => i18n::tr(
                "Cloudflare (1.1.1.1) — быстрый, но у некоторых провайдеров тоже блокируется.",
                "Cloudflare (1.1.1.1) — fast, but some ISPs block it too.",
            ),
            DnsMode::Google => i18n::tr(
                "Google (8.8.8.8) — часто подменяется/блокируется провайдером.",
                "Google (8.8.8.8) — often spoofed or blocked by the ISP.",
            ),
        }
    }

    fn code(self) -> &'static str {
        match self {
            DnsMode::System => "system",
            DnsMode::Quad9 => "quad9",
            DnsMode::Cloudflare => "cloudflare",
            DnsMode::Google => "google",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "system" => Some(DnsMode::System),
            "quad9" => Some(DnsMode::Quad9),
            "cloudflare" => Some(DnsMode::Cloudflare),
            "google" => Some(DnsMode::Google),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct Settings {
    pub lang: Lang,
    pub confirm: bool,
    pub dry_run: bool,
    pub restart_after_apply: bool,
    pub editor: EditorPref,
    pub log_refresh_ms: u64,
    pub dns: DnsMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Ru,
            confirm: true,
            dry_run: true,
            restart_after_apply: true,
            editor: EditorPref::Auto,
            log_refresh_ms: 1500,
            dns: DnsMode::System,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings::default();
        if let Ok(env_lang) = env::var("ZAPRET2_TUI_LANG") {
            if let Some(lang) = Lang::from_code(&env_lang) {
                s.lang = lang;
            }
        }
        if let Some(path) = Self::path() {
            if let Ok(text) = fs::read_to_string(path) {
                s.apply(&text);
            }
        }
        i18n::set_lang(s.lang);
        s
    }

    fn apply(&mut self, text: &str) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "lang" => {
                    if let Some(v) = Lang::from_code(value) {
                        self.lang = v;
                    }
                }
                "confirm" => self.confirm = truthy(value),
                "dry_run" => self.dry_run = truthy(value),
                "restart_after_apply" => self.restart_after_apply = truthy(value),
                "editor" => {
                    if let Some(v) = EditorPref::parse(value) {
                        self.editor = v;
                    }
                }
                "log_refresh_ms" => {
                    if let Ok(v) = value.trim().parse::<u64>() {
                        self.log_refresh_ms = v;
                    }
                }
                "dns" => {
                    if let Some(v) = DnsMode::parse(value) {
                        self.dns = v;
                    }
                }
                _ => {}
            }
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(path) = Self::path() else {
            return Err(i18n::tr(
                "не удалось определить каталог настроек",
                "could not determine the settings directory",
            )
            .into());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "{} {}: {e}",
                    i18n::tr("не удалось создать", "failed to create"),
                    parent.display()
                )
            })?;
        }
        let text = format!(
            "# zapret2-tui settings\n\
             lang={}\n\
             confirm={}\n\
             dry_run={}\n\
             restart_after_apply={}\n\
             editor={}\n\
             log_refresh_ms={}\n\
             dns={}\n",
            self.lang.code(),
            self.confirm as u8,
            self.dry_run as u8,
            self.restart_after_apply as u8,
            self.editor.code(),
            self.log_refresh_ms,
            self.dns.code(),
        );
        fs::write(&path, text).map_err(|e| {
            format!(
                "{} {}: {e}",
                i18n::tr("не удалось записать", "failed to write"),
                path.display()
            )
        })
    }

    pub fn path() -> Option<PathBuf> {
        let base = if let Some(xdg) = env::var_os("XDG_CONFIG_HOME") {
            PathBuf::from(xdg)
        } else {
            user_home()?.join(".config")
        };
        Some(base.join("zapret2-tui").join("settings.conf"))
    }

    pub fn log_interval(&self) -> Option<std::time::Duration> {
        if self.log_refresh_ms == 0 {
            None
        } else {
            Some(std::time::Duration::from_millis(self.log_refresh_ms))
        }
    }

    pub fn log_interval_label(&self) -> String {
        match self.log_refresh_ms {
            0 => i18n::tr("выкл", "off").to_string(),
            ms => format!("{:.1} s", ms as f64 / 1000.0),
        }
    }

    pub fn next_log_interval(&self) -> u64 {
        match self.log_refresh_ms {
            0 => 1000,
            1000 => 2000,
            2000 => 5000,
            _ => 0,
        }
    }
}

fn truthy(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

/// When the TUI runs through sudo, keep settings in the invoking user's home.
fn user_home() -> Option<PathBuf> {
    if let Some(sudo_user) = env::var_os("SUDO_USER") {
        let name = sudo_user.to_string_lossy();
        if !name.is_empty() && name != "root" {
            let home = PathBuf::from(format!("/home/{name}"));
            if home.is_dir() {
                return Some(home);
            }
        }
    }
    env::var_os("HOME").map(PathBuf::from)
}
