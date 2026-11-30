# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · **日本語** · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Windows と Linux で使える **State of Decay 2** 用のModマネージャーです。ドラッグ＆ドロップでModをインストールし、読み込み順を設定し、競合を確認し、プロファイルを切り替え、Nexus Mods からワンクリックでダウンロードできます。

![マイMod（ダークテーマ）](screenshots/mods-dark.png)

## 機能

- `.zip`、`.7z`、`.rar`、`.pak` ファイルをウィンドウにドロップして**インストール**。pak Mod と単体の *cooked* Mod（`.uasset`）の両方に対応し、cooked ファイルはゲーム本来のパスに自動で配置されます。
- 行をドラッグして**読み込み順**を設定。2つのModが同じファイルを変更する場合は、リストの下にあるほうが優先されます。
- **競合**: どのModがどのファイルを上書きしているかを表示します。手動でゲームにコピーした pak も含みます。
- **プロファイル**: 複数のModセットを保存して切り替えられます。
- **Nexus Mods**: 画像、説明、カテゴリ、アップデート表示、「見つける」タブはアカウントなしで使えます。「Nexus Modsでサインイン」（ブラウザーで行い、アプリがパスワードを見ることはありません）すると、ワンクリックでダウンロードとアップデートができます。
- **安全な設計**: Modはマネージャーのライブラリに保管され、ハードリンクでゲームに配置されます。マネージャーが置いていないファイルは決して削除せず、上書きが必要なファイルは先にバックアップします。
- システムに合わせて自動で選ばれる **16 言語**と、ライト・ダーク・システムのテーマ。
- **ほかの言語のためのフォントパッチ**: ゲームのフォントには、トルコ語の ğ ş ı İ をはじめアクセント付き文字のほとんどがありません。*設定 → 言語サポート* で、ラテン文字拡張A のすべての文字（トルコ語、ポーランド語、チェコ語、ルーマニア語、ハンガリー語、クロアチア語など）を各フォントのスタイルでゲーム自身のフォントに追加し、無効化できる MOD としてインストールします。パッチはあなた自身のゲームファイルから作成されるため、フォントファイルが配布されることはありません。

![見つける（ライトテーマ）](screenshots/discover-light.png)

## ダウンロード

最新版は [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest) から入手できます。

| システム | ファイル |
|---|---|
| Windows 10/11（64 ビット） | `SoD2ModManager-<バージョン>-Setup.exe` |
| Windows 10/11（インストール不要） | `SoD2ModManager-<バージョン>-portable-x64.zip` |
| Debian、Ubuntu、Linux Mint | `SoD2-Mod-Manager_<バージョン>_amd64.deb` |
| Fedora、openSUSE | `SoD2-Mod-Manager-<バージョン>-1.x86_64.rpm` |
| すべての Linux ディストリビューション | `SoD2-Mod-Manager_<バージョン>_amd64.AppImage` |

- Windows 用インストーラーは管理者権限が不要で、Microsoft Edge WebView2 がなければインストールします（ポータブル版 zip では、すべての Windows 11 と同様に WebView2 がインストール済みである必要があります）。ファイルはまだコード署名されていないため（[コード署名ポリシー](../CODE_SIGNING_POLICY.md)）、初回起動時に SmartScreen の警告が出ることがあります。「詳細情報」→「実行」を選んでください。
- Linux では `.deb` と `.rpm` パッケージが依存関係として WebKitGTK 4.1 をインストールします。AppImage には同梱されています。
- すべてのリリースは GitHub Actions でビルドされ、`SHA256SUMS.txt`、SBOM、署名付きのビルド証明（アテステーション）が付属します: `sha256sum -c SHA256SUMS.txt --ignore-missing` または `gh attestation verify <ファイル> --repo yusuf-toktas/StateOfDecay2ModManager`。

## 使い方

1. `Saved` フォルダーができるよう一度ゲームを起動してから、SoD2 Mod Manager を開きます。ゲームと `Saved` のフォルダーは自動で見つかり、「設定」で変更できます。
2. Modのアーカイブをウィンドウにドロップするか、**Modを追加**を押します。Nexus Mods からダウンロードしたファイルは自動でModページにリンクされます。
3. 行をドラッグして順番を決め、スイッチでModの有効・無効を切り替えます。変更はゲームを閉じた状態で行ってください。
4. ワンクリックでダウンロードするには、「設定 → Nexus Modsアカウント」を開いて **Nexus Modsでサインイン** を押し、ブラウザーで開いた Nexus Mods のページでアクセスを許可して、`nxm://` オプションを有効にします。（サインインは Nexus Mods がアプリを登録しだい有効になります。それまではサイトで Mod をダウンロードしてアプリにドロップしてください。）
   - **Premium アカウント**: 「ダウンロード」と「アップデート」ボタンでModを直接インストールします。
   - **無料アカウント**: ModのNexusページが開くので、**Mod Manager Download** を押すとModが自動でインストールされます。Nexus Mods は無料アカウントの直接ダウンロードを許可していません。

| | Windows | Linux（Proton を使う Steam） |
|---|---|---|
| Modの配置先 | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| ライブラリと設定 | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus Mods のサインイン（リフレッシュトークンのみ） | Windows 資格情報マネージャー | あなたのユーザーだけが読めるファイル |

pak Mod は `Saved/Paks/NNN-名前_P.pak`（NNN はリスト上の順番）として、cooked Mod は `Saved/Cooked/WindowsNoEditor/` 以下に配置されます。

## 制限事項

- *integration pak* が必要なMod（WWCC など）では、それを作成するために引き続き [Heilos の State of Decay 2 Mod Manager](https://www.nexusmods.com/stateofdecay2/mods/96) が必要です。
- 読み込み順のルールは Unreal Engine 4 の pak 優先度に従います。単体の cooked ファイルは pak より優先されるものとしています。
- フォントパッチはラテン文字の言語の文字を追加するだけで、ゲームを翻訳するものではありません。ゲームのアップデート後は作り直してください。

## セキュリティとプライバシー

- テレメトリーも独自のサーバーもありません。アプリが通信するのは Nexus Mods だけです。[PRIVACY.md](../PRIVACY.md) にすべての通信と、アプリが扱うすべてのファイルを記載しています。
- アプリの保護の仕組みと問題の報告方法: [SECURITY.md](../SECURITY.md)。コード署名: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md)。コンポーネントのライセンス: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)。
- 各バージョンの変更点: [CHANGELOG.md](../CHANGELOG.md)。

## ソースからのビルド

このアプリは Rust と [Tauri 2](https://tauri.app) で作られています。安定版の Rust ツールチェーンが必要です。

- Windows: `./build-windows.ps1` でアプリをビルドし、Inno Setup 6 があればインストーラーも `dist/<version>/` に作成します。
- Windows で Linux 用パッケージを作る場合: Docker Desktop を起動して `./build-linux.ps1` を実行します。
- Linux で Linux 用パッケージを作る場合: `installer/linux/build.sh`（`cargo install tauri-cli --version 2.13.0 --locked` と、`installer/linux/Dockerfile` に記載の WebKitGTK 4.1 開発パッケージが必要）。
- テスト: `cargo test`。

## 翻訳

画面のテキストは `ui/locales/<言語>.json` にあります。言語を追加・改善するには `en.json` をコピーして値を翻訳し、`{プレースホルダー}` はすべてそのまま残してください。`cargo test` がすべてのファイルのキーが同じかどうかを確認します。新しい言語は `ui/app.js` 冒頭の `LANGS` に追加します。

## ライセンス

[Apache License 2.0](../LICENSE)。本プロジェクトは Undead Labs、Microsoft、Nexus Mods とは関係がなく、これらの承認を受けたものでもありません。
