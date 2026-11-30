# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **简体中文** · [繁體中文](README.zh-TW.md)

适用于 Windows 和 Linux 的《腐烂国度2》（**State of Decay 2**）模组管理器。拖放即可安装模组，可以设置加载顺序、查看冲突、切换配置，并从 Nexus Mods 一键下载。

![我的模组（深色主题）](screenshots/mods-dark.png)

## 功能

- 把 `.zip`、`.7z`、`.rar` 或 `.pak` 文件拖到窗口即可**安装**。同时支持 pak 模组和零散的 *cooked* 模组（`.uasset`）；cooked 文件会自动放到游戏的真实路径。
- 拖动行来设置**加载顺序**。两个模组修改同一个文件时，列表中靠下的生效。
- **冲突**：显示哪个模组覆盖了哪个文件，包括手动复制到游戏中的 pak。
- **配置**：保存多套模组组合并随时切换。
- **Nexus Mods**：图片、说明、分类、更新提示和“发现”页无需账户即可使用。“使用 Nexus Mods 登录”（在浏览器中完成，应用永远看不到你的密码）后可一键下载和更新。
- **安全设计**：模组保存在管理器的库中，并通过硬链接放入游戏。不是管理器放置的文件绝不会被删除；任何需要覆盖的文件都会先备份。
- 根据系统自动选择的 **16 种语言**，以及浅色、深色或跟随系统的主题。
- **为更多语言准备的字体补丁**：游戏字体缺少土耳其语的 ğ ş ı İ 以及大多数其他带变音符号的字母。*设置 → 语言支持* 会把整个拉丁文扩展 A（土耳其语、波兰语、捷克语、罗马尼亚语、匈牙利语、克罗地亚语等）按各字体的风格加入游戏自带的字体，并作为可以停用的模组安装。补丁由你自己的游戏文件生成，因此不会分发任何字体文件。

![发现（浅色主题）](screenshots/discover-light.png)

## 下载

在 [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest) 获取最新版本。

| 系统 | 文件 |
|---|---|
| Windows 10/11（64 位） | `SoD2ModManager-<版本>-Setup.exe` |
| Windows 10/11，免安装 | `SoD2ModManager-<版本>-portable-x64.zip` |
| Debian、Ubuntu、Linux Mint | `SoD2-Mod-Manager_<版本>_amd64.deb` |
| Fedora、openSUSE | `SoD2-Mod-Manager-<版本>-1.x86_64.rpm` |
| 任意 Linux 发行版 | `SoD2-Mod-Manager_<版本>_amd64.AppImage` |

- Windows 安装程序无需管理员权限，缺少 Microsoft Edge WebView2 时会自动安装（便携版 zip 需要已安装 WebView2，所有 Windows 11 均已自带）。文件尚未进行代码签名（[代码签名政策](../CODE_SIGNING_POLICY.md)），因此首次启动时 SmartScreen 可能会发出警告：请选择“更多信息”→“仍要运行”。
- 在 Linux 上，`.deb` 和 `.rpm` 软件包会把 WebKitGTK 4.1 作为依赖一起安装；AppImage 自带一份。
- 每个版本均由 GitHub Actions 构建，并附带 `SHA256SUMS.txt`、SBOM 和已签名的构建证明：`sha256sum -c SHA256SUMS.txt --ignore-missing` 或 `gh attestation verify <文件> --repo yusuf-toktas/StateOfDecay2ModManager`。

## 使用方法

1. 先运行一次游戏以生成 `Saved` 文件夹，然后打开 SoD2 Mod Manager。游戏文件夹和 `Saved` 文件夹会被自动找到，也可以在“设置”中修改。
2. 把模组压缩包拖到窗口，或点击**添加模组**。从 Nexus Mods 下载的文件会自动关联到对应的模组页面。
3. 拖动行来调整顺序，用开关启用或停用模组。请在游戏关闭时进行更改。
4. 要一键下载，请打开“设置 → Nexus Mods 账户”，点击 **使用 Nexus Mods 登录**，在浏览器中打开的 Nexus Mods 页面上允许访问，然后开启 `nxm://` 选项。（Nexus Mods 完成本应用的注册后即可登录；在此之前，请在网站上下载模组并拖放到应用中。）
   - **Premium 账户**：“下载”和“更新”按钮会直接安装模组。
   - **免费账户**：会打开模组的 Nexus 页面；在那里点击 **Mod Manager Download**，模组就会自动安装。Nexus Mods 不允许免费账户直接下载。

| | Windows | Linux（使用 Proton 的 Steam） |
|---|---|---|
| 模组部署位置 | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store：`%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| 库和设置 | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus Mods 登录（仅刷新令牌） | Windows 凭据管理器 | 只有你的用户能读取的文件 |

pak 模组会以 `Saved/Paks/NNN-名称_P.pak`（NNN 为列表中的位置）的形式放置，cooked 模组放在 `Saved/Cooked/WindowsNoEditor/` 下。

## 限制

- 需要 *integration pak* 的模组（例如 WWCC）仍需使用 [Heilos 的 State of Decay 2 Mod Manager](https://www.nexusmods.com/stateofdecay2/mods/96) 来生成它。
- 加载顺序规则遵循 Unreal Engine 4 的 pak 优先级；假定零散的 cooked 文件优先于 pak。
- 字体补丁只为使用拉丁字母的语言添加字母，并不翻译游戏。游戏更新后请重新生成。

## 安全与隐私

- 没有遥测，也没有自己的服务器：应用只与 Nexus Mods 通信。[PRIVACY.md](../PRIVACY.md) 列出了每个连接以及应用涉及的每个文件。
- 应用如何保护你以及如何报告问题：[SECURITY.md](../SECURITY.md)。代码签名：[CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md)。组件许可证：[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)。
- 每个版本的变更：[CHANGELOG.md](../CHANGELOG.md)。

## 从源码构建

本应用使用 Rust 和 [Tauri 2](https://tauri.app) 编写，需要稳定版 Rust 工具链。

- Windows：`./build-windows.ps1` 会构建应用；如果安装了 Inno Setup 6，还会在 `dist/<version>/` 中生成安装程序。
- 在 Windows 上构建 Linux 软件包：启动 Docker Desktop，然后运行 `./build-linux.ps1`。
- 在 Linux 上构建 Linux 软件包：`installer/linux/build.sh`（需要 `cargo install tauri-cli --version 2.13.0 --locked` 以及 `installer/linux/Dockerfile` 中列出的 WebKitGTK 4.1 开发包）。
- 测试：`cargo test`。

## 翻译

界面文本位于 `ui/locales/<语言>.json`。要添加或改进某种语言，请复制 `en.json`、翻译其中的值，并保留所有 `{占位符}`；`cargo test` 会检查所有文件的键是否一致。新语言需添加到 `ui/app.js` 顶部的 `LANGS` 中。

## 许可证

[Apache License 2.0](../LICENSE)。本项目与 Undead Labs、Microsoft 或 Nexus Mods 无关，也未获得它们的认可。
