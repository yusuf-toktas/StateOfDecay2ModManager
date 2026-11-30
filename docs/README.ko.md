# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · **한국어** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Windows와 Linux에서 쓰는 **State of Decay 2** 모드 관리자입니다. 끌어다 놓기로 모드를 설치하고, 불러오기 순서를 정하고, 충돌을 확인하고, 프로필을 바꾸고, Nexus Mods에서 한 번의 클릭으로 다운로드할 수 있습니다.

![내 모드, 어두운 테마](screenshots/mods-dark.png)

## 기능

- `.zip`, `.7z`, `.rar`, `.pak` 파일을 창에 끌어다 놓아 **설치**합니다. pak 모드와 낱개 *cooked* 모드(`.uasset`)를 모두 지원하며, cooked 파일은 게임의 실제 경로에 자동으로 놓입니다.
- 행을 끌어서 **불러오기 순서**를 정합니다. 두 모드가 같은 파일을 바꾸면 목록에서 더 아래에 있는 모드가 이깁니다.
- **충돌**: 어떤 모드가 어떤 파일을 덮어쓰는지 보여 줍니다. 직접 게임에 복사한 pak도 포함됩니다.
- **프로필**: 여러 모드 세트를 저장하고 전환할 수 있습니다.
- **Nexus Mods**: 이미지, 설명, 카테고리, 업데이트 표시, 둘러보기 탭은 계정 없이 사용할 수 있습니다. *Nexus Mods로 로그인*하면(브라우저에서 진행되며 앱은 비밀번호를 볼 수 없습니다) 한 번의 클릭으로 다운로드와 업데이트를 할 수 있습니다.
- **안전한 설계**: 모드는 관리자의 라이브러리에 보관되고 하드 링크로 게임에 연결됩니다. 관리자가 넣지 않은 파일은 절대 삭제하지 않으며, 덮어써야 하는 파일은 먼저 백업합니다.
- 시스템에 맞춰 자동으로 선택되는 **16개 언어**와 밝은 테마, 어두운 테마, 시스템 테마.
- **더 많은 언어를 위한 글꼴 패치**: 게임 글꼴에는 터키어 ğ ş ı İ를 비롯한 대부분의 악센트 문자가 없습니다. *설정 → 언어 지원*에서 라틴 확장-A 전체(터키어, 폴란드어, 체코어, 루마니아어, 헝가리어, 크로아티아어 등)를 각 글꼴의 스타일로 게임 자체 글꼴에 추가하고, 끌 수 있는 모드로 설치합니다. 패치는 사용자의 게임 파일로 만들어지므로 글꼴 파일이 배포되지 않습니다.

![둘러보기, 밝은 테마](screenshots/discover-light.png)

## 다운로드

최신 버전은 [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest)에서 받을 수 있습니다.

| 시스템 | 파일 |
|---|---|
| Windows 10/11 (64비트) | `SoD2ModManager-<버전>-Setup.exe` |
| Windows 10/11, 설치 없이 | `SoD2ModManager-<버전>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<버전>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<버전>-1.x86_64.rpm` |
| 모든 Linux 배포판 | `SoD2-Mod-Manager_<버전>_amd64.AppImage` |

- Windows 설치 프로그램은 관리자 권한이 필요 없고, Microsoft Edge WebView2가 없으면 설치합니다(포터블 zip은 모든 Windows 11처럼 WebView2가 이미 설치되어 있어야 합니다). 아직 코드 서명이 되어 있지 않아([코드 서명 정책](../CODE_SIGNING_POLICY.md)) 처음 실행할 때 SmartScreen 경고가 나올 수 있습니다. *추가 정보* → *실행*을 선택하세요.
- Linux에서는 `.deb`와 `.rpm` 패키지가 WebKitGTK 4.1을 의존성으로 설치합니다. AppImage에는 자체 사본이 들어 있습니다.
- 모든 릴리스는 GitHub Actions로 빌드되며 `SHA256SUMS.txt`, SBOM, 서명된 빌드 증명이 함께 제공됩니다: `sha256sum -c SHA256SUMS.txt --ignore-missing` 또는 `gh attestation verify <파일> --repo yusuf-toktas/StateOfDecay2ModManager`.

## 사용 방법

1. `Saved` 폴더가 생기도록 게임을 한 번 실행한 다음 SoD2 Mod Manager를 엽니다. 게임 폴더와 `Saved` 폴더는 자동으로 찾으며 *설정*에서 바꿀 수 있습니다.
2. 모드 압축 파일을 창에 끌어다 놓거나 **모드 추가**를 누릅니다. Nexus Mods에서 받은 파일은 모드 페이지와 자동으로 연결됩니다.
3. 행을 끌어 순서를 정하고 스위치로 모드를 켜고 끕니다. 변경은 게임을 닫은 상태에서 하세요.
4. 한 번의 클릭으로 다운로드하려면 *설정 → Nexus Mods 계정*을 열고 **Nexus Mods로 로그인**을 누른 뒤, 브라우저에 열린 Nexus Mods 페이지에서 접근을 허용하고 `nxm://` 옵션을 켭니다. (로그인은 Nexus Mods가 앱을 등록하는 대로 켜집니다. 그때까지는 웹사이트에서 모드를 다운로드해 앱에 끌어다 놓으세요.)
   - **Premium 계정**: *다운로드*와 *업데이트* 버튼이 모드를 바로 설치합니다.
   - **무료 계정**: 모드의 Nexus 페이지가 열리면 **Mod Manager Download**를 누르세요. 모드가 자동으로 설치됩니다. Nexus Mods는 무료 계정의 직접 다운로드를 허용하지 않습니다.

| | Windows | Linux (Proton을 쓰는 Steam) |
|---|---|---|
| 모드가 배치되는 곳 | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| 라이브러리와 설정 | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus Mods 로그인(갱신 토큰만) | Windows 자격 증명 관리자 | 내 사용자만 읽을 수 있는 파일 |

pak 모드는 `Saved/Paks/NNN-이름_P.pak`(NNN은 목록에서의 순서)으로, cooked 모드는 `Saved/Cooked/WindowsNoEditor/` 아래에 배치됩니다.

## 제한 사항

- *integration pak*이 필요한 모드(예: WWCC)는 그것을 만들기 위해 여전히 [Heilos의 State of Decay 2 Mod Manager](https://www.nexusmods.com/stateofdecay2/mods/96)가 필요합니다.
- 불러오기 순서 규칙은 Unreal Engine 4의 pak 우선순위를 따릅니다. 낱개 cooked 파일이 pak보다 우선한다고 가정합니다.
- 글꼴 패치는 라틴 문자 언어의 글자만 추가하며 게임을 번역하지 않습니다. 게임 업데이트 후 다시 만드세요.

## 보안 및 개인정보

- 원격 측정도, 자체 서버도 없습니다. 앱은 Nexus Mods와만 통신합니다. [PRIVACY.md](../PRIVACY.md)에 모든 연결과 앱이 다루는 모든 파일이 나와 있습니다.
- 앱이 사용자를 보호하는 방법과 문제를 신고하는 방법: [SECURITY.md](../SECURITY.md). 코드 서명: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). 구성 요소 라이선스: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- 버전별 변경 사항: [CHANGELOG.md](../CHANGELOG.md).

## 소스에서 빌드하기

이 앱은 Rust와 [Tauri 2](https://tauri.app)로 만들었습니다. 안정 버전 Rust 도구 모음이 필요합니다.

- Windows: `./build-windows.ps1`이 앱을 빌드하고, Inno Setup 6이 설치되어 있으면 설치 프로그램도 `dist/<version>/`에 만듭니다.
- Windows에서 Linux 패키지 만들기: Docker Desktop을 실행한 뒤 `./build-linux.ps1`을 실행합니다.
- Linux에서 Linux 패키지 만들기: `installer/linux/build.sh` (`cargo install tauri-cli --version 2.13.0 --locked`와 `installer/linux/Dockerfile`에 나온 WebKitGTK 4.1 개발 패키지가 필요합니다).
- 테스트: `cargo test`.

## 번역

화면 텍스트는 `ui/locales/<언어>.json`에 있습니다. 언어를 추가하거나 개선하려면 `en.json`을 복사해 값을 번역하고 모든 `{자리표시자}`를 그대로 두세요. `cargo test`가 모든 파일의 키가 같은지 확인합니다. 새 언어는 `ui/app.js` 맨 위의 `LANGS`에 추가합니다.

## 라이선스

[Apache License 2.0](../LICENSE). 이 프로젝트는 Undead Labs, Microsoft, Nexus Mods와 관련이 없으며 이들의 승인을 받지 않았습니다.
