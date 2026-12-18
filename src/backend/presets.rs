//! Ready-made `NFQWS2_OPT` strategies.
//!
//! Strategies are starting points: DPI behaviour differs between ISPs, so a
//! preset may need tweaking with `blockcheck2.sh`.

use std::path::Path;

use super::Ctx;
use crate::i18n::tr;

pub struct Preset {
    pub name: &'static str,
    pub name_en: &'static str,
    pub desc: &'static str,
    pub desc_en: &'static str,
    pub hostlist: Option<&'static str>,
}

impl Preset {
    pub fn display_name(&self) -> &'static str {
        tr(self.name, self.name_en)
    }

    pub fn display_desc(&self) -> &'static str {
        tr(self.desc, self.desc_en)
    }
}

pub fn all() -> Vec<Preset> {
    vec![
        Preset {
            name: "YouTube + Discord",
            name_en: "YouTube + Discord",
            desc: "Рекомендуемый старт. TLS fake + multidisorder и QUIC fake для YouTube, отдельный мягкий TLS-профиль для Discord (чтобы не рвать соединение), обход Discord voice (STUN/WireGuard). Использует hostlist youtube-discord + служебные списки.",
            desc_en: "Recommended starting point. TLS fake + multidisorder and QUIC fake for YouTube, a separate gentle TLS profile for Discord (so connections are not torn down), and Discord voice bypass (STUN/WireGuard). Uses the youtube-discord hostlist plus helper lists.",
            hostlist: Some(HOSTLIST_YT_DISCORD),
        },
        Preset {
            name: "Мягкая (multisplit)",
            name_en: "Gentle (multisplit)",
            desc: "Без фейков: только multisplit для HTTP/TLS. Низкий риск, подходит как «безопасный» вариант, если агрессивные стратегии ломают соединения.",
            desc_en: "No fakes: only multisplit for HTTP/TLS. Low risk; a safe option when aggressive strategies break connections.",
            hostlist: None,
        },
        Preset {
            name: "Только YouTube",
            name_en: "YouTube only",
            desc: "TLS + QUIC для доменов YouTube/Google Video. Использует отдельный hostlist youtube.",
            desc_en: "TLS + QUIC for YouTube/Google Video domains. Uses a dedicated YouTube hostlist.",
            hostlist: Some(HOSTLIST_YOUTUBE),
        },
        Preset {
            name: "Только Discord",
            name_en: "Discord only",
            desc: "TLS fake для Discord + обход voice (STUN/WireGuard/Discord UDP). Использует hostlist discord.",
            desc_en: "TLS fake for Discord + voice bypass (STUN/WireGuard/Discord UDP). Uses the Discord hostlist.",
            hostlist: Some(HOSTLIST_DISCORD),
        },
        Preset {
            name: "Стандартная (config.default)",
            name_en: "Default (config.default)",
            desc: "Штатная стратегия из config.default zapret2. Применяется ко всему трафику согласно MODE_FILTER — включайте, если не жалко CPU.",
            desc_en: "Stock strategy from zapret2's config.default. Applies to all traffic according to MODE_FILTER — enable it if you have CPU to spare.",
            hostlist: None,
        },
    ]
}

pub const HOSTLIST_YT_DISCORD: &str = "zapret-hosts-youtube-discord.txt";
pub const HOSTLIST_YOUTUBE: &str = "zapret-hosts-youtube.txt";
pub const HOSTLIST_DISCORD: &str = "zapret-hosts-discord.txt";

/// Build the `NFQWS2_OPT` block for preset `idx` rooted at `root`.
pub fn opt(idx: usize, root: &Path) -> String {
    let r = root.display();
    let hl = |name: &str| root.join("ipset").join(name).display().to_string();
    match idx {
        0 => {
            let h = hl(HOSTLIST_YT_DISCORD);
            let hd = hl(HOSTLIST_DISCORD);
            format!(
                "--blob=quic_google:@{r}/files/fake/quic_initial_www_google_com.bin
--blob=tls_google:@{r}/files/fake/tls_clienthello_www_google_com.bin
--filter-tcp=2053,2083,2087,2096,8443 --hostlist={hd} --filter-l7=tls --payload=tls_client_hello --lua-desync=fake:blob=fake_default_tls:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-tcp=443 --filter-l7=tls --hostlist={hd} --payload=tls_client_hello --lua-desync=fake:blob=fake_default_tls:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-tcp=80 --filter-l7=http --hostlist={h} --payload=http_req --lua-desync=fake:blob=fake_default_http:tcp_md5 --lua-desync=multisplit:pos=method+2 --new
--filter-tcp=443 --filter-l7=tls --hostlist={h} --payload=tls_client_hello --lua-desync=fake:blob=tls_google:repeats=10:badsum:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-udp=443 --filter-l7=quic --hostlist={h} --payload=quic_initial --lua-desync=fake:blob=quic_google:repeats=6
--new
--filter-l7=wireguard,stun,discord --payload=wireguard_initiation,wireguard_cookie,stun,discord_ip_discovery --lua-desync=fake:blob=0x00000000000000000000000000000000:repeats=2"
            )
        }
        1 => "--filter-tcp=80 --filter-l7=http --payload=http_req --lua-desync=multisplit:pos=method+2 --new
--filter-tcp=443 --filter-l7=tls --payload=tls_client_hello --lua-desync=multisplit:pos=1,midsld"
            .to_string(),
        2 => {
            let h = hl(HOSTLIST_YOUTUBE);
            format!(
                "--blob=quic_google:@{r}/files/fake/quic_initial_www_google_com.bin
--blob=tls_google:@{r}/files/fake/tls_clienthello_www_google_com.bin
--filter-tcp=80 --filter-l7=http --hostlist={h} --payload=http_req --lua-desync=fake:blob=fake_default_http:tcp_md5 --lua-desync=multisplit:pos=method+2 --new
--filter-tcp=443 --filter-l7=tls --hostlist={h} --payload=tls_client_hello --lua-desync=fake:blob=tls_google:repeats=10:badsum:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-udp=443 --filter-l7=quic --hostlist={h} --payload=quic_initial --lua-desync=fake:blob=quic_google:repeats=6"
            )
        }
        3 => {
            let h = hl(HOSTLIST_DISCORD);
            format!(
                "--filter-tcp=2053,2083,2087,2096,8443 --filter-l7=tls --hostlist={h} --payload=tls_client_hello --lua-desync=fake:blob=fake_default_tls:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-tcp=443 --filter-l7=tls --hostlist={h} --payload=tls_client_hello --lua-desync=fake:blob=fake_default_tls:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-l7=wireguard,stun,discord --payload=wireguard_initiation,wireguard_cookie,stun,discord_ip_discovery --lua-desync=fake:blob=0x00000000000000000000000000000000:repeats=2"
            )
        }
        _ => "--filter-tcp=80 --filter-l7=http <HOSTLIST> --payload=http_req --lua-desync=fake:blob=fake_default_http:tcp_md5 --lua-desync=multisplit:pos=method+2 --new
--filter-tcp=443 --filter-l7=tls <HOSTLIST> --payload=tls_client_hello --lua-desync=fake:blob=fake_default_tls:tcp_md5:tcp_seq=-10000 --lua-desync=multidisorder:pos=1,midsld --new
--filter-udp=443 --filter-l7=quic <HOSTLIST_NOAUTO> --payload=quic_initial --lua-desync=fake:blob=fake_default_quic:repeats=6"
            .to_string(),
    }
}

/// Default hostlist contents for a known generated list.
fn default_hosts(name: &str) -> &'static str {
    match name {
        HOSTLIST_YT_DISCORD => YT_DISCORD_HOSTS,
        HOSTLIST_YOUTUBE => YOUTUBE_HOSTS,
        HOSTLIST_DISCORD => DISCORD_HOSTS,
        _ => "",
    }
}

/// Ensure every hostlist a preset needs exists.
pub fn ensure_hostlists(ctx: &Ctx, idx: usize) -> Result<(), String> {
    match idx {
        0 => {
            ensure_hostlist(ctx, HOSTLIST_YT_DISCORD)?;
            ensure_hostlist(ctx, HOSTLIST_YOUTUBE)?;
            ensure_hostlist(ctx, HOSTLIST_DISCORD)
        }
        2 => ensure_hostlist(ctx, HOSTLIST_YOUTUBE),
        3 => ensure_hostlist(ctx, HOSTLIST_DISCORD),
        _ => Ok(()),
    }
}

/// Create the hostlist file with sane defaults, or top up an auto-generated
/// list with domains added by newer versions (user entries are preserved).
pub fn ensure_hostlist(ctx: &Ctx, name: &str) -> Result<(), String> {
    let path = ctx.ipset_dir().join(name);
    let content = default_hosts(name);
    if content.is_empty() {
        return Ok(());
    }
    if !path.exists() {
        return ctx.write_file(&path, content);
    }
    let Ok(existing) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    // Only touch files this app generated. Hand-written lists are left alone.
    if !existing
        .lines()
        .next()
        .unwrap_or("")
        .contains("zapret2-tui")
    {
        return Ok(());
    }
    let out = merge_hostlist(&existing, content);
    if out == existing {
        return Ok(());
    }
    ctx.write_file(&path, &out)
}

/// Append default domains missing from an existing list, keeping user entries.
fn merge_hostlist(existing: &str, defaults: &str) -> String {
    let have: std::collections::HashSet<String> = existing
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_ascii_lowercase)
        .collect();
    let mut missing: Vec<&str> = Vec::new();
    for line in defaults.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if !have.contains(&l.to_ascii_lowercase()) {
            missing.push(l);
        }
    }
    if missing.is_empty() {
        return existing.to_string();
    }
    let mut out = existing.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    for l in missing {
        out.push_str(l);
        out.push('\n');
    }
    out
}

const YOUTUBE_HOSTS: &str = r#"# YouTube / Google Video — создано zapret2-tui
youtube.com
www.youtube.com
m.youtube.com
youtu.be
youtube-nocookie.com
youtubekids.com
youtubei.googleapis.com
youtube.googleapis.com
youtubeembeddedplayer.googleapis.com
youtube-ui.l.google.com
wide-youtube.l.google.com
yt-video-upload.l.google.com
ytimg.com
ytimg.l.google.com
yt.be
ggpht.com
googleusercontent.com
gstatic.com
yt3.ggpht.com
yt3.googleusercontent.com
yt4.ggpht.com
googlevideo.com
jnn-pa.googleapis.com
play.google.com
google.ru
"#;

const DISCORD_HOSTS: &str = r#"# Discord — создано zapret2-tui
discord.com
discord.gg
discord.media
discord.app
discord.co
discord.dev
discord.design
discord.gift
discord.gifts
discord.new
discord.store
discord.status
discord-activities.com
discordactivities.com
discordapp.com
discordapp.net
discordcdn.com
discordmerch.com
discordpartygames.com
discordsays.com
discordsez.com
discordstatus.com
discord-attachments-uploads-prd.storage.googleapis.com
stable.dl2.discordapp.net
dis.gd
"#;

const YT_DISCORD_HOSTS: &str = r#"# YouTube + Discord — создано zapret2-tui
cloudflare-ech.com
encryptedsni.com
cloudflareaccess.com
cloudflareapps.com
cloudflarebolt.com
cloudflareclient.com
cloudflareinsights.com
cloudflareok.com
cloudflarepartners.com
cloudflareportal.com
cloudflarepreview.com
cloudflareresolve.com
cloudflaressl.com
cloudflarestatus.com
cloudflarestorage.com
cloudflarestream.com
cloudflaretest.com
cloudfront.net
dis.gd
discord-attachments-uploads-prd.storage.googleapis.com
discord.app
discord.co
discord.com
discord.design
discord.dev
discord.gift
discord.gifts
discord.gg
discord.media
discord.new
discord.store
discord.status
discord-activities.com
discordactivities.com
discordapp.com
discordapp.net
discordcdn.com
discordmerch.com
discordpartygames.com
discordsays.com
discordsez.com
discordstatus.com
frankerfacez.com
ffzap.com
betterttv.net
7tv.app
7tv.io
live-video.net
ggpht.com
googleusercontent.com
gstatic.com
yt3.ggpht.com
yt4.ggpht.com
yt3.googleusercontent.com
googlevideo.com
jnn-pa.googleapis.com
stable.dl2.discordapp.net
wide-youtube.l.google.com
youtube-nocookie.com
youtube-ui.l.google.com
youtube.com
youtubeembeddedplayer.googleapis.com
youtubekids.com
youtube.googleapis.com
youtubei.googleapis.com
youtu.be
yt-video-upload.l.google.com
ytimg.com
ytimg.l.google.com
play.google.com
google.ru
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn preset0() -> String {
        opt(0, Path::new("/opt/zapret2"))
    }

    #[test]
    fn preset0_has_gentle_discord_profile() {
        let o = preset0();
        assert!(o.contains(
            "--filter-tcp=443 --filter-l7=tls --hostlist=/opt/zapret2/ipset/zapret-hosts-discord.txt"
        ));
        assert!(o.contains("fake:blob=fake_default_tls"));
        assert!(o.contains("--hostlist=/opt/zapret2/ipset/zapret-hosts-youtube-discord.txt"));
    }

    #[test]
    fn preset0_separates_voice_profile() {
        let o = preset0();
        let quic = o.find("--payload=quic_initial").unwrap();
        let voice = o.find("--payload=wireguard_initiation").unwrap();
        assert!(o[quic..voice].contains("--new"));
    }

    #[test]
    fn default_hosts_cover_video_cdn() {
        for list in [YT_DISCORD_HOSTS, YOUTUBE_HOSTS] {
            for domain in [
                "googlevideo.com",
                "ytimg.com",
                "ggpht.com",
                "googleusercontent.com",
            ] {
                assert!(list.lines().any(|l| l.trim() == domain), "missing {domain}");
            }
        }
        assert!(DISCORD_HOSTS.lines().any(|l| l.trim() == "discord.com"));
    }

    #[test]
    fn merge_keeps_user_entries_and_adds_new_defaults() {
        let existing = "# generated by zapret2-tui\nmy.example.com\ngooglevideo.com\n";
        let out = merge_hostlist(existing, YOUTUBE_HOSTS);
        assert!(out.contains("my.example.com"));
        assert!(out.contains("ggpht.com"));
        // No duplicate of an already present domain.
        assert_eq!(out.matches("\ngooglevideo.com\n").count(), 1);
        assert_eq!(merge_hostlist(&out, YOUTUBE_HOSTS), out);
    }
}
