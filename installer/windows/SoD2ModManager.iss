; SoD2 Mod Manager - Windows installer (Inno Setup 6). Build with ..\..\build-windows.ps1
#ifndef AppVersion
  #define AppVersion "2.2.0"
#endif
; the exe to package (a signed one in CI)
#ifndef AppExeSource
  #define AppExeSource "..\..\target\release\sod2-mod-manager.exe"
#endif
; overridable only so a test install can't touch the real one
#ifndef AppName
  #define AppName "SoD2 Mod Manager"
#endif
#ifndef AppGuid
  #define AppGuid "8E0B6A35-5B2C-4E7D-9C61-2F1C8B9C2D41"
#endif
; the WebView2 data folder (named after the app identifier); a test install must override it too
#ifndef WebViewData
  #define WebViewData "com.sod2modmanager.desktop"
#endif
#define AppExe "sod2-mod-manager.exe"
#define AppPublisher "Yusuf Toktaş"
#define AppURL "https://github.com/yusuf-toktas/StateOfDecay2ModManager"

[Setup]
AppId={{{#AppGuid}}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
AppCopyright=Copyright © 2026 {#AppPublisher}. Apache License 2.0.
VersionInfoVersion={#AppVersion}
VersionInfoProductVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup
VersionInfoCompany={#AppPublisher}
VersionInfoCopyright=Copyright © 2026 {#AppPublisher}. Apache License 2.0.
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; per-user install by default (no admin prompt); the user may choose "all users"
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\..\dist\{#AppVersion}\windows
OutputBaseFilename=SoD2ModManager-{#AppVersion}-Setup
SetupIconFile=..\..\icons\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=auto
CloseApplications=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "uk"; MessagesFile: "compiler:Languages\Ukrainian.isl"
Name: "cs"; MessagesFile: "compiler:Languages\Czech.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "zhcn"; MessagesFile: "ChineseSimplified.isl"
Name: "zhtw"; MessagesFile: "ChineseTraditional.isl"

[CustomMessages]
en.NxmTask=Open Nexus Mods “Mod Manager Download” links with SoD2 Mod Manager
tr.NxmTask=Nexus Mods'taki “Mod Manager Download” bağlantılarını SoD2 Mod Yöneticisi ile aç
de.NxmTask=„Mod Manager Download“-Links von Nexus Mods mit SoD2 Mod Manager öffnen
fr.NxmTask=Ouvrir les liens « Mod Manager Download » de Nexus Mods avec SoD2 Mod Manager
es.NxmTask=Abrir los enlaces “Mod Manager Download” de Nexus Mods con SoD2 Mod Manager
it.NxmTask=Apri i link “Mod Manager Download” di Nexus Mods con SoD2 Mod Manager
ptbr.NxmTask=Abrir os links “Mod Manager Download” do Nexus Mods com o SoD2 Mod Manager
ru.NxmTask=Открывать ссылки «Mod Manager Download» с Nexus Mods в SoD2 Mod Manager
pl.NxmTask=Otwieraj linki „Mod Manager Download” z Nexus Mods w SoD2 Mod Manager
uk.NxmTask=Відкривати посилання «Mod Manager Download» з Nexus Mods у SoD2 Mod Manager
cs.NxmTask=Otevírat odkazy „Mod Manager Download“ z Nexus Mods v SoD2 Mod Manager
nl.NxmTask=“Mod Manager Download”-links van Nexus Mods openen met SoD2 Mod Manager
ja.NxmTask=Nexus Modsの「Mod Manager Download」リンクをSoD2 Mod Managerで開く
ko.NxmTask=Nexus Mods의 “Mod Manager Download” 링크를 SoD2 Mod Manager로 열기
zhcn.NxmTask=使用 SoD2 Mod Manager 打开 Nexus Mods 的“Mod Manager Download”链接
zhtw.NxmTask=使用 SoD2 Mod Manager 開啟 Nexus Mods 的「Mod Manager Download」連結

en.RemoveMods=Also take the mods placed by SoD2 Mod Manager out of the game and delete its mod library and settings?
tr.RemoveMods=SoD2 Mod Yöneticisi'nin oyuna koyduğu modlar da geri alınsın ve mod kütüphanesi ile ayarları silinsin mi?
de.RemoveMods=Sollen auch die von SoD2 Mod Manager abgelegten Mods aus dem Spiel genommen und Mod-Bibliothek und Einstellungen gelöscht werden?
fr.RemoveMods=Retirer aussi du jeu les mods placés par SoD2 Mod Manager et supprimer sa bibliothèque de mods et ses paramètres ?
es.RemoveMods=¿Quitar también del juego los mods que colocó SoD2 Mod Manager y borrar su biblioteca de mods y sus ajustes?
it.RemoveMods=Togliere anche dal gioco le mod messe da SoD2 Mod Manager ed eliminare la libreria delle mod e le impostazioni?
ptbr.RemoveMods=Retirar também do jogo os mods colocados pelo SoD2 Mod Manager e apagar a biblioteca de mods e as configurações?
ru.RemoveMods=Также убрать из игры моды, размещённые SoD2 Mod Manager, и удалить его библиотеку модов и настройки?
pl.RemoveMods=Czy zabrać też z gry mody umieszczone przez SoD2 Mod Manager i usunąć jego bibliotekę modów oraz ustawienia?
uk.RemoveMods=Також прибрати з гри моди, розміщені SoD2 Mod Manager, і видалити його бібліотеку модів та налаштування?
cs.RemoveMods=Odebrat také ze hry mody umístěné aplikací SoD2 Mod Manager a smazat její knihovnu modů a nastavení?
nl.RemoveMods=Ook de mods die SoD2 Mod Manager heeft geplaatst uit het spel halen en de modbibliotheek en instellingen verwijderen?
ja.RemoveMods=SoD2 Mod Managerがゲームに置いたModも外し、Modライブラリと設定を削除しますか？
ko.RemoveMods=SoD2 Mod Manager가 게임에 넣은 모드도 빼고 모드 라이브러리와 설정을 삭제할까요?
zhcn.RemoveMods=是否同时从游戏中撤下 SoD2 Mod Manager 放置的模组，并删除其模组库和设置？
zhtw.RemoveMods=是否同時從遊戲中撤下 SoD2 Mod Manager 放置的模組，並刪除其模組資料庫和設定？

en.WebView2=Installing Microsoft Edge WebView2 Runtime…
tr.WebView2=Microsoft Edge WebView2 Runtime kuruluyor…
de.WebView2=Microsoft Edge WebView2 Runtime wird installiert …
fr.WebView2=Installation de Microsoft Edge WebView2 Runtime…
es.WebView2=Instalando Microsoft Edge WebView2 Runtime…
it.WebView2=Installazione di Microsoft Edge WebView2 Runtime…
ptbr.WebView2=Instalando o Microsoft Edge WebView2 Runtime…
ru.WebView2=Установка Microsoft Edge WebView2 Runtime…
pl.WebView2=Instalowanie Microsoft Edge WebView2 Runtime…
uk.WebView2=Установлення Microsoft Edge WebView2 Runtime…
cs.WebView2=Instalace Microsoft Edge WebView2 Runtime…
nl.WebView2=Microsoft Edge WebView2 Runtime installeren…
ja.WebView2=Microsoft Edge WebView2 Runtimeをインストールしています…
ko.WebView2=Microsoft Edge WebView2 Runtime 설치 중…
zhcn.WebView2=正在安装 Microsoft Edge WebView2 Runtime…
zhtw.WebView2=正在安裝 Microsoft Edge WebView2 Runtime…

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "nxm"; Description: "{cm:NxmTask}"; GroupDescription: "Nexus Mods"

[Files]
Source: "{#AppExeSource}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\PRIVACY.md"; DestDir: "{app}"; Flags: ignoreversion
; Microsoft's own installer, only run when the WebView2 runtime is missing (build-windows.ps1 checks its signature)
Source: "MicrosoftEdgeWebview2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: NeedsWebView2

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "{cm:WebView2}"; Check: NeedsWebView2; Flags: waituntilterminated
; the app registers nxm:// itself so it can remember and later restore the previous handler (e.g. Vortex)
Filename: "{app}\{#AppExe}"; Parameters: "--register-nxm"; Tasks: nxm; Flags: runhidden waituntilterminated
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\{#AppExe}"; Parameters: "--unregister-nxm"; Flags: runhidden waituntilterminated; RunOnceId: "UnregisterNxm"

[UninstallDelete]
; WebView2 cache of the app window (no user data)
Type: filesandordirs; Name: "{localappdata}\{#WebViewData}"

[Code]
function HasWebView2(Root: Integer; Key: String): Boolean;
var
  V: String;
begin
  Result := RegQueryStringValue(Root, Key, 'pv', V) and (V <> '') and (V <> '0.0.0.0');
end;

function NeedsWebView2: Boolean;
begin
  Result := not (HasWebView2(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}')
    or HasWebView2(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ResultCode: Integer;
begin
  { Asked before the files go: optionally undeploy the mods and delete the library. }
  if (CurUninstallStep = usUninstall) and not UninstallSilent then
    if MsgBox(CustomMessage('RemoveMods'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      Exec(ExpandConstant('{app}\{#AppExe}'), '--purge --delete-data', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;
