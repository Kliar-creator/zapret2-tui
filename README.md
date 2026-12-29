# zapret2-tui

[English](README.en.md) | [Русский](README.md) | [Инструкция по установке](INSTALL.ru.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/Kliar-creator/zapret2-tui/actions/workflows/ci.yml/badge.svg)](https://github.com/Kliar-creator/zapret2-tui/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)

**`zapret2-tui`** — терминальный интерфейс для управления
[zapret2](https://github.com/bol-van/zapret2) (`nfqws2`) на Linux. Сервис,
стратегии обхода DPI, hostlist-ы, журнал и проверка доступности сайтов —
в одном окне.

Программа написана на Rust (ratatui + crossterm) и собирается в один бинарник.
Она не реализует обход DPI сама — TUI управляет уже установленным zapret2
в `/opt/zapret2` и сервисом `zapret2` (systemd, OpenRC или runit —
менеджер определяется автоматически).

```
┌ Состояние ─────────────────────────────────┐┌ Действия ─────────────────────┐
│ ✔ Установлен: /opt/zapret2                 ││ ▸ ▶  Запустить сервис          │
│ Сервис:         ● active · uptime 12м 4с   ││   ■  Остановить сервис         │
│ Автозапуск:     ✔ включён                  ││   ⟳  Перезапустить             │
│ nfqws2 PID:     1234                       ││   ⏻  Выключить автозапуск      │
│ FWTYPE:         nftables  MODE_FILTER: …   ││   ⬇  Обновить zapret2          │
│ NFQWS2_ENABLE:  1 (включён)   правил: 5    ││   ✎  Редактировать config      │
└────────────────────────────────────────────┘│   ⚙  Подбор стратегии          │
                                              └────────────────────────────────┘
```

## Скриншоты

![Вкладка «Обзор»](docs/screenshots/overview.png)

*Обзор: состояние сервиса, действия и вывод задачи.*

![Вкладка «Тесты»](docs/screenshots/tests.png)

*Тесты: проверка доступности Discord, YouTube, Google, Cloudflare и Twitch.*

## Возможности

### Обзор
- статус установки, commit zapret2, состояние и uptime сервиса, PID-ы `nfqws2`;
- запуск / остановка / перезапуск сервиса, включение и выключение автозапуска;
- установка и обновление zapret2 из Git (клонирование, сборка,
  `install_easy.sh`);
- вывод прогресса установки прямо в TUI;
- открытие `config` в `$EDITOR`.

### Стратегия
- готовые пресеты `NFQWS2_OPT`:
  - **YouTube + Discord** — TLS fake + multidisorder и QUIC fake для YouTube,
    отдельный мягкий TLS-профиль для Discord, а также voice-профиль
    (STUN/WireGuard);
  - **Мягкая (multisplit)** — без фейков, низкий риск;
  - **Только YouTube** и **Только Discord** — с отдельными hostlist-ами;
  - **Стандартная (`config.default`)** — штатная стратегия zapret2;
- проверка стратегии через `nfqws2 --dry-run` перед записью;
- резервная копия `config` с меткой времени при каждом изменении;
- быстрое переключение `NFQWS2_ENABLE` и `FWTYPE`;
- запуск `blockcheck2.sh` для подбора стратегии под конкретного провайдера
  (если нет `nslookup`/`host`, TUI предложит установить `bind` на Arch).

### Хостлисты
- список всех `ipset/*.txt` с количеством доменов и предпросмотром;
- добавление домена в выбранный файл (`a`);
- редактирование файла в `$EDITOR`;
- при применении пресета недостающие hostlist-ы создаются автоматически,
  а авто-созданные списки пополняются новыми доменами без потери ваших записей.

### Логи
- логи сервиса: `journalctl -u zapret2` (systemd), syslog (OpenRC) или
  `/var/log/zapret2/current` (runit) — с фильтрацией по уровням и режимом
  follow;
- прокрутка и пауза.

### Тесты
- проверка Discord, YouTube, Google, Cloudflare и Twitch через `curl`;
- HTTP-код, время ответа, OK/FAIL и текст ошибки.

### Настройки
- язык интерфейса (русский / English);
- подтверждения, dry-run, перезапуск после изменений;
- выбор редактора, интервал обновления логов;
- выбор DNS-провайдера, проверка подмены DNS и применение DNS через
  NetworkManager.

## Требования

- Linux с systemd, OpenRC или runit (поддерживаются также Artix, Alpine, Void и Gentoo);
- установленный [zapret2](https://github.com/bol-van/zapret2) в `/opt/zapret2`
  (или путь в `ZAPRET2_DIR`);
- `nftables` или `iptables`, `ipset` и `libnetfilter_queue` для zapret2;
- Rust 1.75+ и Cargo для сборки из исходников;
- `curl` для вкладки «Тесты»;
- NetworkManager (`nmcli`) для действия «Применить DNS»;
- для логов без `sudo`: группа `systemd-journal` на systemd либо доступ на
  чтение `/var/log/messages` / `/var/log/zapret2/current` на OpenRC/runit;
- root для управления сервисом, записи `config` и установки zapret2.

## Установка

Зависимости по дистрибутивам, пошаговая настройка, обновление и удаление описаны
в [инструкции по установке](INSTALL.ru.md).

### Arch Linux (pacman)

Доступен подписанный бинарный репозиторий:

```bash
curl -fsSL https://kliar-creator.github.io/zapret2-tui/arch/key.gpg -o /tmp/zapret2-tui-key.gpg
sudo pacman-key --add /tmp/zapret2-tui-key.gpg
sudo pacman-key --lsign-key 0E08B0F99C70E654CEC23D3B73B648FB98AC1FA3
printf '\n[zapret2-tui]\nSigLevel = Required DatabaseRequired\nServer = https://kliar-creator.github.io/zapret2-tui/arch/$arch\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu zapret2-tui
```

Пакет называется `zapret2-tui` (удаление: `sudo pacman -Rns zapret2-tui`).
Его также можно собрать локально из `packaging/arch`:

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui/packaging/arch
makepkg -si
```

### Debian / Ubuntu (APT-репозиторий)

```bash
sudo install -d /usr/share/keyrings
curl -fsSL https://kliar-creator.github.io/zapret2-tui/key.gpg | sudo gpg --dearmor -o /usr/share/keyrings/zapret2-tui.gpg
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/zapret2-tui.gpg] https://kliar-creator.github.io/zapret2-tui stable main" | sudo tee /etc/apt/sources.list.d/zapret2-tui.list
sudo apt update
sudo apt install zapret2-tui
```

Отдельный `.deb` также прикреплён к
[GitHub Releases](https://github.com/Kliar-creator/zapret2-tui/releases):

```bash
sudo apt install ./zapret2-tui_0.1.5-1_amd64.deb
```

### Void Linux (XBPS-репозиторий)

```bash
sudo tee /etc/xbps.d/zapret2-tui.conf >/dev/null <<'EOF'
repository=https://kliar-creator.github.io/zapret2-tui/xbps
EOF
sudo xbps-install -Sy zapret2-tui
```

При первом обращении XBPS предложит импортировать RSA-ключ репозитория —
подтвердите импорт (`Y`). Удаление: `sudo xbps-remove zapret2-tui`.

Пакет также можно собрать локально:

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
sudo xbps-install -Sy rust cargo xbps
./packaging/void/build-xbps.sh
```

### Gentoo Linux (OpenRC)

```bash
sudo emerge --ask dev-vcs/git dev-build/make sys-devel/gcc dev-lang/rust \
    net-firewall/nftables net-firewall/ipset net-libs/libnetfilter_queue \
    net-misc/curl net-dns/bind net-misc/networkmanager
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
```

В Gentoo по умолчанию используется OpenRC; systemd и runit также определяются
автоматически. Пакеты Portage нужно установить вручную до **Установить zapret2**
в TUI. Подробнее — в [инструкции по установке](INSTALL.ru.md).

### Из исходников

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
sudo zapret2-tui
```

`install.sh` собирает release-бинарник и устанавливает его в
`/usr/local/bin/zapret2-tui` (переменная `PREFIX` учитывается).

Ручная установка:

```bash
cargo build --release --locked
sudo install -Dm755 target/release/zapret2-tui /usr/local/bin/zapret2-tui
```

Установка только для текущего пользователя (без root):

```bash
cargo build --release --locked
install -Dm755 target/release/zapret2-tui ~/.local/bin/zapret2-tui
```

Убедитесь, что `~/.local/bin` есть в `PATH`. Для root-режима используйте
`sudo "$(command -v zapret2-tui)"` либо установите бинарник системно, чтобы
работала команда `sudo zapret2-tui`.

Запуск из исходников:

```bash
cargo run --release
sudo ./target/release/zapret2-tui
```

## Быстрый старт

1. Запустите приложение с правами root:

   ```bash
   sudo zapret2-tui
   ```

2. Если zapret2 ещё не установлен, откройте **Обзор → Установить zapret2**.
   TUI проверит `git`/`make`/`gcc`, при необходимости поставит
   `libnetfilter_queue` (pacman/apk/xbps; в Gentoo установите пакеты заранее),
   склонирует zapret2, соберёт его под
   вашу систему инициализации, включит `NFQWS2_ENABLE=1` и `FWTYPE=nftables`
   (или `iptables`), выполнит `install_easy.sh` и включит/запустит сервис.

3. Откройте **Стратегия**, выберите **YouTube + Discord** и нажмите `Enter`.

4. Откройте **Тесты** и нажмите `a`, чтобы проверить все цели.

5. Если провайдеру нужны другие параметры, запустите `blockcheck2.sh` клавишей
   `b` и подставьте найденные опции в `NFQWS2_OPT` (`e` — редактирование
   `config`).

## Пресеты

| Пресет | Что делает | Hostlist |
|---|---|---|
| **YouTube + Discord** | TLS fake + multidisorder и QUIC fake для YouTube, отдельный мягкий TLS-профиль для Discord и voice-профиль STUN/WireGuard | `zapret-hosts-youtube-discord.txt` + `zapret-hosts-discord.txt` |
| **Мягкая (multisplit)** | TLS/HTTP multisplit без фейков; самый безопасный старт | весь перенаправленный трафик |
| **Только YouTube** | TLS + QUIC для доменов YouTube/Google Video | `zapret-hosts-youtube.txt` |
| **Только Discord** | Мягкий TLS-обход Discord и обработка voice | `zapret-hosts-discord.txt` |
| **Стандартная (`config.default`)** | Штатная стратегия zapret2 согласно `MODE_FILTER` | — |

При применении пресета приложение намеренно выставляет `MODE_FILTER=none` и
`NFQWS2_ENABLE=1`, а также запускает сервис, если он был остановлен (когда
включена настройка «Перезапуск после изменений»). `MODE_FILTER=none` пропускает
трафик всех кандидатных портов до `nfqws2`, после чего фильтры `--hostlist`
внутри `NFQWS2_OPT` решают, что именно десинхронизировать. Без этого пустые
ipsets `zapret-ip` не пропустили бы трафик в очередь.

## Горячие клавиши

Все горячие клавиши работают в английской и русской (ЙЦУКЕН) раскладке.

| Клавиша | Действие |
|---|---|
| `Tab` / `Shift+Tab`, `1`…`7` | переключение разделов |
| `↑` `↓`, `Enter` | выбор и выполнение действия |
| `r` | обновить данные раздела (Обзор, Стратегия, Хостлисты, Логи) |
| `?` | помощь |
| `q`, `Ctrl+C` | выход |

**Обзор:** `↑`/`↓` + `Enter` — выполнить действие; `r` — обновить;
`l` — перейти к логам.

**Стратегия:** `↑`/`↓` + `Enter` — применить пресет; `e` — редактор `config`;
`t` — переключить `NFQWS2_ENABLE`; `f` — переключить `FWTYPE`;
`b` — `blockcheck2.sh`; `r` — перечитать `config`; `PgUp`/`PgDn` — прокрутка.

**Хостлисты:** `↑`/`↓` + `Enter` — редактор файла; `a` — добавить домен;
`r` — обновить список.

**Логи:** `↑`/`↓`, `j`/`k`, `PgUp`/`PgDn` — прокрутка; `End`/`G`/`f` —
live-режим; `c` — очистить экран (журнал не удаляется); `r` — обновить.

**Тесты:** `↑`/`↓` + `Enter` — проверить одну цель; `a` — проверить все.

**Настройки:** `↑`/`↓` — выбор; `←`/`→`, `h`/`l`, `Space` или `Enter` —
изменить.

## Настройки и переменные окружения

Настройки хранятся в `~/.config/zapret2-tui/settings.conf`
(учитывается `$XDG_CONFIG_HOME`):

```ini
# zapret2-tui settings
lang=ru
confirm=1
dry_run=1
restart_after_apply=1
editor=auto
log_refresh_ms=1500
dns=system
```

| Переменная | Значение |
|---|---|
| `ZAPRET2_DIR` | каталог установки zapret2 (по умолчанию `/opt/zapret2`) |
| `ZAPRET2_TUI_LANG` | начальный язык интерфейса: `ru` или `en` |
| `EDITOR` / `VISUAL` | редактор, если в настройках выбран `auto` |

Действие **Проверить DNS** разрешает `www.youtube.com` через системный
резолвер, Quad9, Cloudflare и Google с помощью сырых UDP DNS-запросов
(`dig` не нужен) и показывает, какой резолвер возвращает ответы.
**Применить DNS** меняет активное соединение NetworkManager (`ipv4.dns`,
`ipv4.ignore-auto-dns yes`) и поднимает его заново; вариант **Системный**
возвращает DNS от DHCP.

## Как это работает

- Каталог установки: `/opt/zapret2` (переопределяется `ZAPRET2_DIR`).
- Конфиг: `/opt/zapret2/config`. TUI меняет `NFQWS2_ENABLE`, `FWTYPE` и блок
  `NFQWS2_OPT`. Перед каждой записью создаётся
  `config.zapret2-tui.<timestamp>.bak`.
- Сервис (определяется автоматически):
  - systemd: `systemctl start|stop|restart|enable|disable zapret2`;
  - OpenRC: `rc-service zapret2 start|stop|restart|status`,
    `rc-update add|del zapret2`;
  - runit: `sv up|down|restart <service-dir>`; автозапуск — ссылка в
    `/var/service` или `/run/runit/service` без файла `down`, а выключение
    автозапуска создаёт `down` и не останавливает работающий сервис.
- Hostlist-ы: `/opt/zapret2/ipset/*.txt`.
- Логи: `journalctl -u zapret2` (systemd), syslog (OpenRC) или
  `/var/log/zapret2/current` (runit).
- Проверки: `curl -sS -o /dev/null -w '%{http_code} %{time_total}' --max-time 9`.
- `FWTYPE` и маркеры `<HOSTLIST>` обрабатываются init-скриптами zapret2;
  для `--dry-run` TUI добавляет `--lua-init=@…/lua/*.lua` и убирает маркеры.

## Решение проблем

**Сайт YouTube открывается, а видео не воспроизводится.**
Примените **YouTube + Discord**, убедитесь, что сервис активен, и перезапустите
браузер. Видеосегменты отдаются с `*.googlevideo.com`; пресет явно покрывает
`googlevideo.com`, `ytimg.com`, `ggpht.com` и связанные домены. Если не помогло,
проверьте DNS и запустите `blockcheck2.sh`.

**Discord зависает или страницы грузятся очень долго.**
Используйте актуальный пресет **YouTube + Discord**: для Discord в нём отдельный
мягкий TLS-профиль без агрессивного `tls_google` с `badsum`. Если у вас свой
конфиг, держите отдельное правило для Discord без `badsum` и `repeats=10`.

**Похоже, DNS подменяется.**
Откройте **Настройки → Проверить DNS**. Если системный резолвер возвращает
`NXDOMAIN` или пустой ответ, а Quad9 работает, выберите **Quad9** и нажмите
**Применить DNS** (нужен root). DNS можно задать и вручную через `nmcli`.

**Сервис не запускается после применения пресета.**
Включите **Настройки → Перезапуск после изменений**. Приложение запускает
сервис, если он был неактивен; иначе используйте **Обзор → Запустить сервис**.

**Логи пустые без root.**
На systemd добавьте пользователя в группу `systemd-journal` и войдите заново;
на OpenRC/runit убедитесь, что у пользователя есть доступ на чтение
`/var/log/messages` или `/var/log/zapret2/current`. Либо запускайте TUI через
`sudo`.

**`blockcheck2.sh` жалуется на отсутствие `nslookup`.**
Установите `bind` (Arch), `dnsutils` (Debian/Ubuntu), `bind-utils`
(Fedora/Void) или `bind-tools` (Alpine). На Arch TUI предложит установить
`bind` автоматически.

**Пресет не помогает.**
Пресеты — это отправная точка, а не гарантия: поведение DPI зависит от
провайдера и региона. Запустите `blockcheck2.sh` (`b`) и используйте найденные
параметры.

## Ограничения и правовая информация

- Приложение не содержит zapret2 и не обходит DPI само — оно только редактирует
  его конфигурацию и управляет сервисом.
- Пресет **Стандартная** применяет штатную стратегию ко всему трафику согласно
  `MODE_FILTER`; на слабом CPU это может быть заметно.
- Обход DPI может быть ограничен законом или условиями провайдера. Используйте
  программу ответственно и на свой риск. Авторы не дают никаких гарантий;
  см. [LICENSE](LICENSE).

## Разработка

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked
```

GitHub Actions workflow в `.github/workflows/ci.yml` выполняет те же проверки
при push и pull request. Pull request-ы и сообщения об ошибках приветствуются.

## Лицензия

MIT — см. [LICENSE](LICENSE).
