# Инструкция по установке

[English](INSTALL.md) | [Русский](INSTALL.ru.md)

Пошаговая установка **zapret2-tui** и zapret2 в Linux с systemd, OpenRC или
runit. Система инициализации определяется автоматически. Краткая версия есть в
[README](README.md).

## Требования

| Компонент | Зачем | Примечание |
|---|---|---|
| Linux + systemd, OpenRC или runit | управление сервисом | определяется автоматически: `systemctl`, `rc-service`/`rc-update` или `sv` |
| Rust 1.75+ и Cargo | сборка `zapret2-tui` | проще всего через [rustup](https://rustup.rs) |
| `git`, `make`, `gcc` | установка/сборка zapret2 | нужны, только если zapret2 ещё не установлен |
| `nftables` (или `iptables`) | firewall-бэкенд zapret2 | предпочтителен `nftables` |
| `ipset`, `libnetfilter_queue` | зависимости zapret2 | для сборки нужны заголовки |
| `curl` | вкладка «Тесты», rustup | |
| `nslookup` или `host` | `blockcheck2.sh` | пакеты `bind` / `dnsutils` / `bind-utils` / `net-dns/bind` |
| NetworkManager (`nmcli`) | действие «Применить DNS» | необязательно, только для смены DNS из TUI |
| доступ к логам | чтение логов без `sudo` | группа `systemd-journal` на systemd; чтение `/var/log/messages` или `/var/log/zapret2/current` на OpenRC/runit; с `sudo zapret2-tui` работает всегда |

Для управления сервисом, записи `/opt/zapret2/config` и установки zapret2 нужны
права root.

## 1. Установите системные пакеты

Выберите свою дистрибуцию. Если `rustc --version` старше 1.75 или команда не
найдена, поставьте Rust через rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

Rust из rustup доступен только вашему пользователю; системные пакеты можно
установить до или после него.

### Arch Linux

```bash
sudo pacman -S --needed git make gcc rust nftables ipset libnetfilter_queue \
    curl bind networkmanager
```

### Debian / Ubuntu

```bash
sudo apt update
sudo apt install -y git make gcc libc6-dev nftables ipset \
    libnetfilter-queue-dev curl dnsutils network-manager
```

Затем установите Rust через rustup, как показано выше: пакет `rustc` в стабильном
Debian может быть старше 1.75.

### Fedora

```bash
sudo dnf install -y git make gcc rust cargo nftables ipset \
    libnetfilter_queue-devel curl bind-utils NetworkManager
```

### Alpine Linux (OpenRC)

```bash
sudo apk add git make gcc musl-dev linux-headers rust cargo nftables ipset \
    libnetfilter_queue-dev libmnl-dev libnfnetlink-dev zlib-dev curl \
    bind-tools networkmanager
```

### Void Linux (runit)

```bash
sudo xbps-install -Sy git make gcc rust cargo nftables ipset \
    libnetfilter_queue-devel libmnl-devel libnfnetlink-devel zlib-devel \
    curl bind-utils NetworkManager
```

### Gentoo Linux (по умолчанию OpenRC)

```bash
sudo emerge --ask dev-vcs/git dev-build/make sys-devel/gcc dev-lang/rust \
    net-firewall/nftables net-firewall/ipset net-libs/libnetfilter_queue \
    net-misc/curl net-dns/bind net-misc/networkmanager
```

Вместо `dev-lang/rust` можно установить `dev-lang/rust-bin`, чтобы не собирать
Rust с нуля. В Gentoo по умолчанию используется OpenRC; профили с systemd и
runit также поддерживаются и определяются автоматически. `net-dns/bind` даёт
`nslookup` и `host`; `net-misc/networkmanager` необязателен (для действия
«Применить DNS»). Если вы используете `iptables` вместо `nftables`, установите
также `net-firewall/iptables` и `net-firewall/ipset`. Portage не автоматизирован
TUI, поэтому установите пакеты до нажатия **Установить zapret2**.

Artix Linux с OpenRC или runit использует пакеты Arch (установите пакеты своей
системы инициализации вместо systemd, если их ещё нет).

Проверьте инструменты:

```bash
rustc --version   # должно быть 1.75 или новее
cargo --version
```

## 2. Установите zapret2-tui

### Arch Linux (pacman)

Доступен подписанный бинарный репозиторий
https://kliar-creator.github.io/zapret2-tui:

```bash
curl -fsSL https://kliar-creator.github.io/zapret2-tui/arch/key.gpg -o /tmp/zapret2-tui-key.gpg
sudo pacman-key --add /tmp/zapret2-tui-key.gpg
sudo pacman-key --lsign-key 0E08B0F99C70E654CEC23D3B73B648FB98AC1FA3
printf '\n[zapret2-tui]\nSigLevel = Required DatabaseRequired\nServer = https://kliar-creator.github.io/zapret2-tui/arch/$arch\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu zapret2-tui
```

Либо соберите пакет локально:

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui/packaging/arch
makepkg -si
```

Чтобы только собрать пакет без установки, выполните `makepkg`, затем
`sudo pacman -U zapret2-tui-0.1.5-1-x86_64.pkg.tar.zst`. Удаление:
`sudo pacman -Rns zapret2-tui`.

Пакет также подготовлен для AUR; после публикации его можно установить через
`yay -S zapret2-tui`.

### Debian / Ubuntu (APT-репозиторий)

```bash
sudo install -d /usr/share/keyrings
curl -fsSL https://kliar-creator.github.io/zapret2-tui/key.gpg | sudo gpg --dearmor -o /usr/share/keyrings/zapret2-tui.gpg
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/zapret2-tui.gpg] https://kliar-creator.github.io/zapret2-tui stable main" | sudo tee /etc/apt/sources.list.d/zapret2-tui.list
sudo apt update
sudo apt install zapret2-tui
```

Либо установите отдельный `.deb` из
[GitHub Releases](https://github.com/Kliar-creator/zapret2-tui/releases):

```bash
sudo apt install ./zapret2-tui_0.1.5-1_amd64.deb
```

Собрать `.deb` самостоятельно на Debian/Ubuntu:

```bash
./packaging/debian/build-deb.sh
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
Пакет также прикреплён к
[GitHub Releases](https://github.com/Kliar-creator/zapret2-tui/releases) как
`.xbps`; его можно установить из локального репозитория:

```bash
mkdir -p "$HOME/xbps-local"
xbps-rindex -a zapret2-tui-*.xbps
sudo xbps-install -R "$HOME/xbps-local" zapret2-tui
```

Собрать `.xbps` самостоятельно:

```bash
sudo xbps-install -Sy rust cargo xbps
./packaging/void/build-xbps.sh
```

Для сборки через `xbps-src` используйте шаблон `packaging/void/template`.

### Из исходников (системная установка, рекомендуется)

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
```

В Gentoo это та же команда после установки пакетов из шага 1.

`install.sh` собирает release-бинарник с `--locked` и устанавливает его в
`/usr/local/bin/zapret2-tui`. Если скрипт запущен не от root, для копирования
используется `sudo`. Для установки в другой системный префикс запустите скрипт
от root, например `sudo PREFIX=/opt/zapret2-tui ./install.sh`.

Проверьте результат:

```bash
zapret2-tui --version
```

### Из исходников (для пользователя, без root)

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
cargo build --release --locked
install -Dm755 target/release/zapret2-tui "$HOME/.local/bin/zapret2-tui"
```

Убедитесь, что `$HOME/.local/bin` есть в `PATH`. Для root-режима вызывайте
бинарник по полному пути, потому что `sudo` обычно сбрасывает `PATH`:

```bash
sudo "$(command -v zapret2-tui)"
```

## 4. Установите zapret2

Если zapret2 уже установлен в `/opt/zapret2`, переходите к следующему шагу.

Запустите TUI от root:

```bash
sudo zapret2-tui
```

1. Откройте **Обзор** (вкладка `1`).
2. Выберите **Установить zapret2** и нажмите `Enter`, затем подтвердите.
3. TUI выполнит:
   - проверит наличие `git`, `make` и `gcc`;
   - установит `libnetfilter_queue` через `pacman` на Arch, если его нет;
   - склонирует `https://github.com/bol-van/zapret2` в `/opt/zapret2`;
   - соберёт его через `make systemd` на systemd либо `make all` на
     OpenRC/runit (без зависимости от `libsystemd`);
   - выставит `NFQWS2_ENABLE=1` и `FWTYPE=nftables` (или `iptables`, если
     `nft` недоступен);
   - выполнит `install_easy.sh`, включит автозапуск и запустит/перезапустит
     сервис через обнаруженную систему инициализации.

На Debian/Ubuntu и Fedora заранее установите зависимости из шага 1 вручную,
прежде чем запускать установку из TUI.

Если `/opt/zapret2` уже существует, но не является Git-репозиторием, установщик
остановится и попросит сначала переместить или удалить этот каталог.

Проверка после установки:

```bash
# systemd
systemctl is-active zapret2
journalctl -u zapret2 -n 20 --no-pager

# OpenRC
rc-service zapret2 status
rc-update show default | grep zapret2

# runit
sv status /var/service/zapret2      # на Artix: /run/runit/service/zapret2
```

### Особенности OpenRC и runit

На OpenRC штатный `install_easy.sh` устанавливает `/etc/init.d/zapret2`
(симлинк на `/opt/zapret2/init.d/openrc/zapret2`) и включает его через
`rc-update add zapret2`. TUI проверяет автозапуск по `/etc/runlevels`, а логи
читает из syslog (`/var/log/messages`, `/var/log/syslog`). На Alpine при
необходимости установите `openrc` и управляйте сервисом из консоли через
`rc-service zapret2 start`. В Gentoo (OpenRC) убедитесь, что запущен syslog-демон
(например, `app-admin/sysklogd`), если вкладка «Логи» пуста; команды управления
сервисом — те же `rc-service` / `rc-update`, что указаны выше.

На runit TUI сам устанавливает сервисный каталог: `/etc/sv/zapret2` на Void
или `/etc/runit/sv/zapret2` на Artix, со скриптами `run`/`finish`, вызывающими
`/opt/zapret2/init.d/sysv/zapret2`. Автозапуск включается симлинком в активный
runsvdir (`/var/service` на Void, `/run/runit/service` на Artix) без файла
`down`, запуск и перезапуск выполняются через `sv`. Если есть `svlogd`,
создаётся `log/run` и логи пишутся в `/var/log/zapret2/current`.

Действия сервиса и автозапуска независимы, как в systemd и OpenRC:

- **Запустить сервис** запускает его через `sv up`, но не включает автозапуск:
  при необходимости ссылка создаётся вместе с файлом `down`, поэтому после
  перезагрузки сервис сам не стартует;
- **Остановить сервис** выполняет `sv down` и не меняет состояние автозапуска;
- **Включить автозапуск** убирает файл `down` (и при необходимости создаёт
  ссылку), не запуская и не останавливая сервис;
- **Выключить автозапуск** создаёт файл `down` и не останавливает работающий
  сервис; если сервис остановлен, ссылка из runsvdir удаляется.

## 5. Первый запуск и стратегия

Запустите приложение с правами root:

```bash
sudo zapret2-tui
```

1. Откройте **Стратегия** (вкладка `2`).
2. Выберите **YouTube + Discord** и нажмите `Enter`, затем подтвердите.
   Приложение сохранит резервную копию текущего `config`, запишет `NFQWS2_OPT`,
   выставит `MODE_FILTER=none` и `NFQWS2_ENABLE=1`, а также перезапустит или
   запустит сервис.
3. Откройте **Тесты** (вкладка `5`) и нажмите `a`, чтобы проверить встроенные
   цели.
4. Если сайт YouTube открывается, но видео не воспроизводится, или не работает
   другой сервис — запустите `blockcheck2.sh` клавишей `b` на вкладке
   «Стратегия» и скорректируйте `NFQWS2_OPT` (`e` — редактирование `config`).

Пресеты — это отправная точка; поведение DPI зависит от провайдера и региона.
Диагностика описана в [README](README.md#решение-проблем).

## Обновление

Обновление TUI:

```bash
cd zapret2-tui
git pull --ff-only
./install.sh
```

Сам zapret2 обновляется через **Обзор → Обновить zapret2** внутри
`sudo zapret2-tui`. TUI выполнит `git fetch`/`git reset --hard origin/master`,
пересоберёт zapret2 и перезапустит сервис.

## Удаление

Удалить TUI:

```bash
sudo rm -f /usr/local/bin/zapret2-tui
rm -f "$HOME/.local/bin/zapret2-tui"
rm -rf "$HOME/.config/zapret2-tui"
```

zapret2 удаляется своим скриптом:

```bash
sudo /opt/zapret2/uninstall_easy.sh
```

Штатный uninstaller знает про systemd и OpenRC, но не про runit. На runit
дополнительно удалите сервисный каталог и ссылку, если они остались:

```bash
sudo rm -f /var/service/zapret2 /etc/runit/runsvdir/default/zapret2
sudo rm -rf /etc/sv/zapret2 /etc/runit/sv/zapret2
```

## Решение проблем при установке

| Проблема | Решение |
|---|---|
| `cargo: command not found` | Установите Rust через rustup и откройте новый терминал или выполните `source "$HOME/.cargo/env"` |
| Версия Rust слишком старая | `rustup update stable`; пакеты `rustc` в дистрибутивах часто старше 1.75 |
| `sudo zapret2-tui: command not found` при установке для пользователя | Используйте `sudo "$(command -v zapret2-tui)"` или установите системно через `./install.sh` |
| Permission denied при записи config/управлении сервисом | Запускайте TUI через `sudo`: для записи `config` и управления сервисом нужны права root |
| Не найден `libnetfilter_queue` | Установите `libnetfilter_queue` (Arch), `libnetfilter-queue-dev` (Debian), `libnetfilter_queue-devel` (Fedora/Void/Artix) или `net-libs/libnetfilter_queue` (Gentoo) |
| `/opt/zapret2 exists, but it is not a git repository` | Переместите или удалите `/opt/zapret2` вручную и повторите установку |
| `blockcheck2.sh` не находит `nslookup` | Установите `bind` (Arch), `dnsutils` (Debian), `bind-utils` (Fedora/Void), `bind-tools` (Alpine) или `net-dns/bind` (Gentoo) |
| Логи пустые без `sudo` | На systemd добавьте пользователя в группу `systemd-journal` и войдите заново; на OpenRC/runit разрешите чтение `/var/log/messages` или `/var/log/zapret2/current` |
