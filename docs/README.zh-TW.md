# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · **繁體中文**

適用於 Windows 與 Linux 的《腐爛國度2》（**State of Decay 2**）模組管理工具。拖放即可安裝模組，還能設定載入順序、查看衝突、切換設定檔，並從 Nexus Mods 一鍵下載。

![我的模組（深色主題）](screenshots/mods-dark.png)

## 功能

- 把 `.zip`、`.7z`、`.rar` 或 `.pak` 檔案拖到視窗即可**安裝**。同時支援 pak 模組與零散的 *cooked* 模組（`.uasset`）；cooked 檔案會自動放到遊戲的實際路徑。
- 拖曳列來設定**載入順序**。兩個模組修改同一個檔案時，清單中較下方的生效。
- **衝突**：顯示哪個模組覆蓋了哪個檔案，包括手動複製到遊戲中的 pak。
- **設定檔**：保存多套模組組合並隨時切換。
- **Nexus Mods**：圖片、說明、分類、更新提示和「探索」頁不需要帳戶就能使用。「使用 Nexus Mods 登入」（在瀏覽器中完成，應用程式永遠看不到你的密碼）後即可一鍵下載與更新。
- **安全設計**：模組保存在管理工具的資料庫中，並透過硬連結放入遊戲。不是管理工具放置的檔案絕不會被刪除；任何需要覆蓋的檔案都會先備份。
- 依系統自動選擇的 **16 種語言**，以及淺色、深色或跟隨系統的主題。
- **為更多語言準備的字型修補**：遊戲字型缺少土耳其語的 ğ ş ı İ 以及大多數其他帶變音符號的字母。*設定 → 語言支援* 會把整個拉丁文擴充 A（土耳其語、波蘭語、捷克語、羅馬尼亞語、匈牙利語、克羅埃西亞語等）依各字型的風格加入遊戲本身的字型，並以可停用的模組安裝。修補由你自己的遊戲檔案產生，因此不會散布任何字型檔案。

![探索（淺色主題）](screenshots/discover-light.png)

## 下載

請到 [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest) 取得最新版本。

| 系統 | 檔案 |
|---|---|
| Windows 10/11（64 位元） | `SoD2ModManager-<版本>-Setup.exe` |
| Windows 10/11，免安裝 | `SoD2ModManager-<版本>-portable-x64.zip` |
| Debian、Ubuntu、Linux Mint | `SoD2-Mod-Manager_<版本>_amd64.deb` |
| Fedora、openSUSE | `SoD2-Mod-Manager-<版本>-1.x86_64.rpm` |
| 任何 Linux 發行版 | `SoD2-Mod-Manager_<版本>_amd64.AppImage` |

- Windows 安裝程式不需要系統管理員權限，缺少 Microsoft Edge WebView2 時會自動安裝（可攜版 zip 需要已安裝 WebView2，所有 Windows 11 皆已內建）。檔案尚未進行程式碼簽章（[程式碼簽章政策](../CODE_SIGNING_POLICY.md)），因此首次啟動時 SmartScreen 可能會顯示警告：請選擇「其他資訊」→「仍要執行」。
- 在 Linux 上，`.deb` 與 `.rpm` 套件會把 WebKitGTK 4.1 當作相依套件一併安裝；AppImage 則內含一份。
- 每個版本皆由 GitHub Actions 建置，並附上 `SHA256SUMS.txt`、SBOM 與已簽署的建置證明：`sha256sum -c SHA256SUMS.txt --ignore-missing` 或 `gh attestation verify <檔案> --repo yusuf-toktas/StateOfDecay2ModManager`。

## 使用方式

1. 先執行一次遊戲以產生 `Saved` 資料夾，再開啟 SoD2 Mod Manager。遊戲資料夾與 `Saved` 資料夾會自動找到，也可以在「設定」中變更。
2. 把模組壓縮檔拖到視窗，或按下**新增模組**。從 Nexus Mods 下載的檔案會自動連結到對應的模組頁面。
3. 拖曳列來調整順序，並用開關啟用或停用模組。請在遊戲關閉時進行變更。
4. 若要一鍵下載，請開啟「設定 → Nexus Mods 帳戶」，按下 **使用 Nexus Mods 登入**，在瀏覽器開啟的 Nexus Mods 頁面上允許存取，然後開啟 `nxm://` 選項。（Nexus Mods 完成本應用程式的註冊後即可登入；在此之前，請在網站上下載模組並拖放到應用程式中。）
   - **Premium 帳戶**：「下載」與「更新」按鈕會直接安裝模組。
   - **免費帳戶**：會開啟模組的 Nexus 頁面；在那裡按下 **Mod Manager Download**，模組就會自動安裝。Nexus Mods 不允許免費帳戶直接下載。

| | Windows | Linux（使用 Proton 的 Steam） |
|---|---|---|
| 模組部署位置 | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store：`%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| 資料庫與設定 | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus Mods 登入（僅重新整理權杖） | Windows 認證管理員 | 只有你的使用者能讀取的檔案 |

pak 模組會以 `Saved/Paks/NNN-名稱_P.pak`（NNN 為清單中的位置）的形式放置，cooked 模組則放在 `Saved/Cooked/WindowsNoEditor/` 底下。

## 限制

- 需要 *integration pak* 的模組（例如 WWCC）仍需使用 [Heilos 的 State of Decay 2 Mod Manager](https://www.nexusmods.com/stateofdecay2/mods/96) 來產生它。
- 載入順序規則依循 Unreal Engine 4 的 pak 優先順序；假設零散的 cooked 檔案優先於 pak。
- 字型修補只為使用拉丁字母的語言加入字母，並不翻譯遊戲。遊戲更新後請重新產生。

## 安全性與隱私權

- 沒有遙測，也沒有自己的伺服器：應用程式只與 Nexus Mods 通訊。[PRIVACY.md](../PRIVACY.md) 列出了每個連線以及應用程式會用到的每個檔案。
- 應用程式如何保護你以及如何回報問題：[SECURITY.md](../SECURITY.md)。程式碼簽章：[CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md)。元件授權：[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)。
- 各版本的變更：[CHANGELOG.md](../CHANGELOG.md)。

## 從原始碼建置

本應用程式以 Rust 與 [Tauri 2](https://tauri.app) 撰寫，需要穩定版的 Rust 工具鏈。

- Windows：`./build-windows.ps1` 會建置應用程式；若已安裝 Inno Setup 6，還會在 `dist/<version>/` 中產生安裝程式。
- 在 Windows 上建置 Linux 套件：啟動 Docker Desktop，然後執行 `./build-linux.ps1`。
- 在 Linux 上建置 Linux 套件：`installer/linux/build.sh`（需要 `cargo install tauri-cli --version 2.13.0 --locked` 以及 `installer/linux/Dockerfile` 中列出的 WebKitGTK 4.1 開發套件）。
- 測試：`cargo test`。

## 翻譯

介面文字位於 `ui/locales/<語言>.json`。若要新增或改進某種語言，請複製 `en.json`、翻譯其中的值，並保留所有 `{預留位置}`；`cargo test` 會檢查所有檔案的鍵是否一致。新語言需加入 `ui/app.js` 開頭的 `LANGS`。

## 授權

[Apache License 2.0](../LICENSE)。本專案與 Undead Labs、Microsoft 或 Nexus Mods 無關，也未獲得它們的認可。
