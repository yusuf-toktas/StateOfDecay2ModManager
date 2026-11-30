# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · **Русский** · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Менеджер модов для **State of Decay 2** под Windows и Linux. Устанавливайте моды перетаскиванием, задавайте порядок загрузки, смотрите конфликты, переключайте профили и скачивайте с Nexus Mods в один клик.

![Мои моды, тёмная тема](screenshots/mods-dark.png)

## Возможности

- **Установка** файлов `.zip`, `.7z`, `.rar` или `.pak` простым перетаскиванием в окно. Работают и pak-моды, и отдельные *cooked*-моды (`.uasset`); cooked-файлы автоматически размещаются по настоящим путям игры.
- **Порядок загрузки** — перетаскиванием строк. Если два мода меняют один файл, побеждает тот, что ниже в списке.
- **Конфликты**: видно, какой мод перекрывает какой файл, включая pak-файлы, скопированные в игру вручную.
- **Профили**: храните несколько наборов модов и переключайтесь между ними.
- **Nexus Mods**: изображения, описания, категории, отметки об обновлениях и вкладка «Обзор» работают без аккаунта. Подключите аккаунт, чтобы скачивать и обновлять моды в один клик.
- **Безопасность**: моды хранятся в библиотеке менеджера и подключаются к игре жёсткими ссылками. Файлы, которые разместил не менеджер, никогда не удаляются; всё, что нужно перезаписать, сначала сохраняется в резервную копию.
- **16 языков**, выбираемых автоматически по системе, со светлой, тёмной или системной темой.

![Обзор, светлая тема](screenshots/discover-light.png)

## Загрузка

Последняя версия — на странице [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Система | Файл |
|---|---|
| Windows 10/11 (64 бит) | `SoD2ModManager-<версия>-Setup.exe` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<версия>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<версия>-1.x86_64.rpm` |
| Любой дистрибутив Linux | `SoD2-Mod-Manager_<версия>_amd64.AppImage` |

- Установщику для Windows не нужны права администратора; если Microsoft Edge WebView2 отсутствует, он установит его. Файлы пока не подписаны, поэтому при первом запуске SmartScreen может показать предупреждение: выберите *Подробнее* → *Выполнить в любом случае*.
- В Linux пакеты `.deb` и `.rpm` устанавливают WebKitGTK 4.1 как зависимость; AppImage содержит собственную копию.

## Использование

1. Запустите игру один раз, чтобы появилась папка `Saved`, затем откройте SoD2 Mod Manager. Папки игры и `Saved` определяются автоматически, их можно изменить в *Настройках*.
2. Перетащите архивы модов в окно или нажмите **Добавить мод**. Файлы, скачанные с Nexus Mods, автоматически привязываются к странице мода.
3. Перетаскивайте строки, чтобы задать порядок, и включайте или отключайте моды переключателями. Вносите изменения при закрытой игре.
4. Для скачивания в один клик откройте *Настройки → Аккаунт Nexus Mods*, вставьте [личный API-ключ](https://www.nexusmods.com/users/myaccount?tab=api) и включите параметр `nxm://`.
   - **Аккаунты Premium**: кнопки *Скачать* и *Обновить* устанавливают моды напрямую.
   - **Бесплатные аккаунты**: откроется страница мода на Nexus; нажмите там **Mod Manager Download**, и мод установится автоматически. Nexus Mods не разрешает прямые загрузки для бесплатных аккаунтов.

| | Windows | Linux (Steam с Proton) |
|---|---|---|
| Куда устанавливаются моды | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Библиотека и настройки | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| API-ключ Nexus | Диспетчер учётных данных Windows | файл, который может читать только ваш пользователь |

Pak-моды размещаются как `Saved/Paks/NNN-имя_P.pak` (NNN — позиция в списке), cooked-моды — в `Saved/Cooked/WindowsNoEditor/`.

## Ограничения

- Для модов, которым нужен *integration pak* (например, WWCC), по-прежнему нужен [State of Decay 2 Mod Manager от Heilos](https://www.nexusmods.com/stateofdecay2/mods/96), чтобы его собрать.
- Правило порядка загрузки следует приоритету pak-файлов Unreal Engine 4; предполагается, что отдельные cooked-файлы сильнее pak-файлов.

## Сборка из исходного кода

Приложение написано на Rust с использованием [Tauri 2](https://tauri.app). Нужен стабильный набор инструментов Rust.

- Windows: `./build-windows.ps1` собирает приложение и, если установлен Inno Setup 6, установщик в `dist/`.
- Пакеты Linux в Windows: запустите Docker Desktop и выполните `./build-linux.ps1`.
- Пакеты Linux в Linux: `installer/linux/build.sh` (нужны `cargo install tauri-cli --version "^2"` и пакеты разработки WebKitGTK 4.1, перечисленные в `installer/linux/Dockerfile`).
- Тесты: `cargo test`.

## Переводы

Тексты интерфейса находятся в `ui/locales/<язык>.json`. Чтобы добавить или улучшить язык, скопируйте `en.json`, переведите значения и сохраните все `{заполнители}`; `cargo test` проверяет, что во всех файлах одинаковые ключи. Новые языки добавляются в `LANGS` в начале `ui/app.js`.

## Лицензия

[Apache License 2.0](../LICENSE). Проект не связан с Undead Labs, Microsoft или Nexus Mods и не одобрен ими.
