# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · **Українська** · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Менеджер модів для **State of Decay 2** у Windows і Linux. Установлюйте моди перетягуванням, задавайте порядок завантаження, переглядайте конфлікти, перемикайте профілі й завантажуйте з Nexus Mods одним клацанням.

![Мої моди, темна тема](screenshots/mods-dark.png)

## Можливості

- **Установлення** файлів `.zip`, `.7z`, `.rar` або `.pak` простим перетягуванням у вікно. Працюють і pak-моди, і окремі *cooked*-моди (`.uasset`); cooked-файли автоматично розміщуються за справжніми шляхами гри.
- **Порядок завантаження** — перетягуванням рядків. Якщо два моди змінюють той самий файл, перемагає той, що нижче у списку.
- **Конфлікти**: видно, який мод перекриває який файл, зокрема pak-файли, скопійовані в гру вручну.
- **Профілі**: зберігайте кілька наборів модів і перемикайтеся між ними.
- **Nexus Mods**: зображення, описи, категорії, позначки оновлень і вкладка «Огляд» працюють без акаунта. Підключіть акаунт, щоб завантажувати й оновлювати моди одним клацанням.
- **Безпека**: моди зберігаються в бібліотеці менеджера й підключаються до гри жорсткими посиланнями. Файли, які розмістив не менеджер, ніколи не видаляються; усе, що треба перезаписати, спершу зберігається в резервну копію.
- **16 мов**, що вибираються автоматично за системою, зі світлою, темною або системною темою.

![Огляд, світла тема](screenshots/discover-light.png)

## Завантаження

Останню версію можна отримати на сторінці [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Система | Файл |
|---|---|
| Windows 10/11 (64 біт) | `SoD2ModManager-<версія>-Setup.exe` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<версія>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<версія>-1.x86_64.rpm` |
| Будь-який дистрибутив Linux | `SoD2-Mod-Manager_<версія>_amd64.AppImage` |

- Інсталятору для Windows не потрібні права адміністратора; якщо Microsoft Edge WebView2 відсутній, він його встановить. Файли поки не підписані, тож під час першого запуску SmartScreen може показати попередження: виберіть *Докладніше* → *Усе одно запустити*.
- У Linux пакети `.deb` і `.rpm` установлюють WebKitGTK 4.1 як залежність; AppImage містить власну копію.

## Використання

1. Запустіть гру один раз, щоб з'явилася папка `Saved`, потім відкрийте SoD2 Mod Manager. Папки гри та `Saved` визначаються автоматично, їх можна змінити в *Налаштуваннях*.
2. Перетягніть архіви модів у вікно або натисніть **Додати мод**. Файли, завантажені з Nexus Mods, автоматично прив'язуються до сторінки мода.
3. Перетягуйте рядки, щоб задати порядок, і вмикайте чи вимикайте моди перемикачами. Вносьте зміни, коли гру закрито.
4. Щоб завантажувати одним клацанням, відкрийте *Налаштування → Акаунт Nexus Mods*, вставте [особистий API-ключ](https://www.nexusmods.com/users/myaccount?tab=api) і ввімкніть параметр `nxm://`.
   - **Акаунти Premium**: кнопки *Завантажити* та *Оновити* встановлюють моди напряму.
   - **Безкоштовні акаунти**: відкриється сторінка мода на Nexus; натисніть там **Mod Manager Download**, і мод установиться автоматично. Nexus Mods не дозволяє прямі завантаження для безкоштовних акаунтів.

| | Windows | Linux (Steam із Proton) |
|---|---|---|
| Куди встановлюються моди | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Бібліотека та налаштування | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| API-ключ Nexus | Диспетчер облікових даних Windows | файл, який може читати лише ваш користувач |

Pak-моди розміщуються як `Saved/Paks/NNN-назва_P.pak` (NNN — позиція у списку), cooked-моди — у `Saved/Cooked/WindowsNoEditor/`.

## Обмеження

- Для модів, яким потрібен *integration pak* (наприклад, WWCC), і далі потрібен [State of Decay 2 Mod Manager від Heilos](https://www.nexusmods.com/stateofdecay2/mods/96), щоб його створити.
- Правило порядку завантаження відповідає пріоритету pak-файлів Unreal Engine 4; вважається, що окремі cooked-файли сильніші за pak-файли.

## Збирання з вихідного коду

Застосунок написано на Rust з [Tauri 2](https://tauri.app). Потрібен стабільний набір інструментів Rust.

- Windows: `./build-windows.ps1` збирає застосунок і, якщо встановлено Inno Setup 6, інсталятор у `dist/`.
- Пакети Linux у Windows: запустіть Docker Desktop і виконайте `./build-linux.ps1`.
- Пакети Linux у Linux: `installer/linux/build.sh` (потрібні `cargo install tauri-cli --version "^2"` і пакети розробки WebKitGTK 4.1, перелічені в `installer/linux/Dockerfile`).
- Тести: `cargo test`.

## Переклади

Тексти інтерфейсу містяться в `ui/locales/<мова>.json`. Щоб додати або покращити мову, скопіюйте `en.json`, перекладіть значення й збережіть усі `{заповнювачі}`; `cargo test` перевіряє, що всі файли мають однакові ключі. Нові мови додаються до `LANGS` на початку `ui/app.js`.

## Ліцензія

[Apache License 2.0](../LICENSE). Проєкт не пов'язаний з Undead Labs, Microsoft чи Nexus Mods і не схвалений ними.
