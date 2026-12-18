# Инструкция по установке

[English](INSTALL.md) | [Русский](INSTALL.ru.md)

Пошаговая установка **zapret2-tui** и zapret2 в Linux с systemd. Краткая версия
есть в [README](README.md).

## Требования

| Компонент | Зачем | Примечание |
|---|---|---|
| Linux + systemd | управление сервисом | для юнита `zapret2` используется `systemctl` |
| Rust 1.75+ и Cargo | сборка `zapret2-tui` | проще всего через [rustup](https://rustup.rs) |
| `git`, `make`, `gcc` | установка/сборка zapret2 | нужны, только если zapret2 ещё не установлен |
| `nftables` (или `iptables`) | firewall-бэкенд zapret2 | предпочтителен `nftables` |
| `ipset`, `libnetfilter_queue` | зависимости zapret2 | для сборки нужны заголовки |
| `curl` | вкладка «Тесты», rustup | |
| `nslookup` или `host` | `blockcheck2.sh` | пакеты `bind` / `dnsutils` / `bind-utils` |
| NetworkManager (`nmcli`) | действие «Применить DNS» | необязательно, только для смены DNS из TUI |
| группа `systemd-journal` или root | чтение логов без `sudo` | с `sudo zapret2-tui` работает всегда |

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
`sudo pacman -U zapret2-tui-0.1.2-1-x86_64.pkg.tar.zst`. Удаление:
`sudo pacman -Rns zapret2-tui`.

Пакет также подготовлен для AUR. Регистрация в AUR временно закрыта; после
публикации пакета в AUR его можно установить через `yay -S zapret2-tui`.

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
sudo apt install ./zapret2-tui_0.1.2-1_amd64.deb
```

Собрать `.deb` самостоятельно на Debian/Ubuntu:

```bash
./packaging/debian/build-deb.sh
```

### Из исходников (системная установка, рекомендуется)

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
```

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
   - соберёт его через `make systemd`;
   - выставит `NFQWS2_ENABLE=1` и `FWTYPE=nftables` (или `iptables`, если
     `nft` недоступен);
   - выполнит `install_easy.sh`, включит systemd-юнит и запустит сервис.

На Debian/Ubuntu и Fedora заранее установите зависимости из шага 1 вручную,
прежде чем запускать установку из TUI.

Если `/opt/zapret2` уже существует, но не является Git-репозиторием, установщик
остановится и попросит сначала переместить или удалить этот каталог.

Проверка после установки:

```bash
systemctl is-active zapret2
journalctl -u zapret2 -n 20 --no-pager
```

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

## Решение проблем при установке

| Проблема | Решение |
|---|---|
| `cargo: command not found` | Установите Rust через rustup и откройте новый терминал или выполните `source "$HOME/.cargo/env"` |
| Версия Rust слишком старая | `rustup update stable`; пакеты `rustc` в дистрибутивах часто старше 1.75 |
| `sudo zapret2-tui: command not found` при установке для пользователя | Используйте `sudo "$(command -v zapret2-tui)"` или установите системно через `./install.sh` |
| Permission denied при записи config/управлении сервисом | Запускайте TUI через `sudo`: для записи `config` и systemd нужны права root |
| Не найден `libnetfilter_queue` | Установите `libnetfilter_queue` (Arch), `libnetfilter-queue-dev` (Debian) или `libnetfilter_queue-devel` (Fedora) |
| `/opt/zapret2 exists, but it is not a git repository` | Переместите или удалите `/opt/zapret2` вручную и повторите установку |
| `blockcheck2.sh` не находит `nslookup` | Установите `bind` (Arch), `dnsutils` (Debian) или `bind-utils` (Fedora) |
| Логи пустые без `sudo` | Добавьте пользователя в группу `systemd-journal` и войдите заново |
