# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · **Italiano** · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Un gestore di mod per **State of Decay 2** su Windows e Linux. Installa le mod con il trascinamento, imposta l'ordine di caricamento, controlla i conflitti, cambia profilo e scarica da Nexus Mods con un clic.

![Le mie mod, tema scuro](screenshots/mods-dark.png)

## Funzionalità

- **Installa** file `.zip`, `.7z`, `.rar` o `.pak` trascinandoli nella finestra. Funzionano sia le mod pak sia le mod *cooked* sciolte (`.uasset`); i file cooked vengono collocati automaticamente nei percorsi reali del gioco.
- **Ordine di caricamento** trascinando le righe. Quando due mod modificano lo stesso file, vince quella più in basso nell'elenco.
- **Conflitti**: scopri quale mod sovrascrive ogni file, compresi i pak copiati a mano nel gioco.
- **Profili**: tieni più set di mod e passa dall'uno all'altro.
- **Nexus Mods**: immagini, descrizioni, categorie, avvisi di aggiornamento e la scheda Scopri funzionano senza account. *Accedi con Nexus Mods* (nel browser; l'app non vede mai la tua password) per scaricare e aggiornare con un clic.
- **Sicuro per progettazione**: le mod restano nella libreria del gestore e vengono collegate al gioco con hardlink. I file che il gestore non ha messo non vengono mai eliminati; tutto ciò che va sovrascritto viene prima salvato.
- **16 lingue**, scelte automaticamente in base al sistema, con tema chiaro, scuro o di sistema.
- **Patch dei font per altre lingue**: i font del gioco non hanno le lettere turche ğ ş ı İ né la maggior parte delle altre lettere accentate. *Impostazioni → Supporto lingue* aggiunge tutto il latino esteso A (turco, polacco, ceco, rumeno, ungherese, croato e altre) ai font del gioco, nello stile di ciascuno, e lo installa come una mod che puoi disattivare. Viene creata dai tuoi file del gioco, quindi nessun file di font viene distribuito.

![Scopri, tema chiaro](screenshots/discover-light.png)

## Download

Scarica l'ultima versione da [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Sistema | File |
|---|---|
| Windows 10/11 (64 bit) | `SoD2ModManager-<versione>-Setup.exe` |
| Windows 10/11, senza installazione | `SoD2ModManager-<versione>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<versione>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<versione>-1.x86_64.rpm` |
| Qualsiasi distribuzione Linux | `SoD2-Mod-Manager_<versione>_amd64.AppImage` |

- Il programma di installazione per Windows non richiede diritti di amministratore e installa Microsoft Edge WebView2 se manca (lo zip portatile richiede che sia già installato, come su ogni Windows 11). I file non sono ancora firmati ([politica di firma del codice](../CODE_SIGNING_POLICY.md)), quindi SmartScreen potrebbe avvisare al primo avvio: scegli *Ulteriori informazioni* → *Esegui comunque*.
- Su Linux i pacchetti `.deb` e `.rpm` installano WebKitGTK 4.1 come dipendenza; l'AppImage include il proprio.
- Ogni versione è compilata da GitHub Actions e include `SHA256SUMS.txt`, uno SBOM e attestazioni di build firmate: `sha256sum -c SHA256SUMS.txt --ignore-missing` oppure `gh attestation verify <file> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Utilizzo

1. Avvia il gioco una volta perché esista la cartella `Saved`, poi apri SoD2 Mod Manager. Le cartelle del gioco e `Saved` vengono rilevate automaticamente e si possono cambiare nelle *Impostazioni*.
2. Trascina gli archivi delle mod nella finestra o premi **Aggiungi mod**. I file scaricati da Nexus Mods vengono collegati automaticamente alla loro pagina.
3. Trascina le righe per impostare l'ordine e usa gli interruttori per attivare o disattivare le mod. Apporta le modifiche a gioco chiuso.
4. Per scaricare con un clic, apri *Impostazioni → Account Nexus Mods*, premi **Accedi con Nexus Mods**, consenti l'accesso nella pagina di Nexus Mods che si apre nel browser e attiva l'opzione `nxm://`. (L'accesso verrà attivato non appena Nexus Mods avrà registrato l'app; nel frattempo scarica le mod dal sito e trascinale nell'app.)
   - **Account Premium**: i pulsanti *Scarica* e *Aggiorna* installano le mod direttamente.
   - **Account gratuiti**: si apre la pagina Nexus della mod; premi **Mod Manager Download** e la mod si installa automaticamente. Nexus Mods non consente download diretti agli account gratuiti.

| | Windows | Linux (Steam con Proton) |
|---|---|---|
| Dove vengono installate le mod | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Libreria e impostazioni | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Accesso a Nexus Mods (solo il token di aggiornamento) | Gestione credenziali di Windows | un file leggibile solo dal tuo utente |

Le mod pak vengono collocate come `Saved/Paks/NNN-nome_P.pak` (NNN è la posizione nell'elenco) e le mod cooked in `Saved/Cooked/WindowsNoEditor/`.

## Limitazioni

- Le mod che richiedono un *integration pak* (ad esempio WWCC) hanno ancora bisogno del [State of Decay 2 Mod Manager di Heilos](https://www.nexusmods.com/stateofdecay2/mods/96) per crearlo.
- La regola dell'ordine di caricamento segue la priorità dei pak di Unreal Engine 4; si presume che i file cooked sciolti prevalgano sui pak.
- La patch dei font aggiunge lettere solo per le lingue con alfabeto latino; non traduce il gioco. Ricreala dopo un aggiornamento del gioco.

## Sicurezza e privacy

- Nessuna telemetria e nessun server proprio: l'app comunica solo con Nexus Mods. [PRIVACY.md](../PRIVACY.md) elenca ogni connessione e ogni file che tocca.
- Come l'app ti protegge e come segnalare un problema: [SECURITY.md](../SECURITY.md). Firma del codice: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Licenze dei componenti: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- Le modifiche di ogni versione: [CHANGELOG.md](../CHANGELOG.md).

## Compilare dai sorgenti

L'applicazione è scritta in Rust con [Tauri 2](https://tauri.app). Serve la toolchain Rust stabile.

- Windows: `./build-windows.ps1` compila l'applicazione e, con Inno Setup 6 installato, il programma di installazione in `dist/<version>/`.
- Pacchetti Linux da Windows: avvia Docker Desktop ed esegui `./build-linux.ps1`.
- Pacchetti Linux su Linux: `installer/linux/build.sh` (richiede `cargo install tauri-cli --version 2.13.0 --locked` e i pacchetti di sviluppo WebKitGTK 4.1 elencati in `installer/linux/Dockerfile`).
- Test: `cargo test`.

## Traduzioni

I testi dell'interfaccia si trovano in `ui/locales/<lingua>.json`. Per aggiungere o migliorare una lingua, copia `en.json`, traduci i valori e mantieni ogni `{segnaposto}`; `cargo test` verifica che tutti i file abbiano le stesse chiavi. Le nuove lingue si aggiungono a `LANGS` all'inizio di `ui/app.js`.

## Licenza

[Licenza Apache 2.0](../LICENSE). Questo progetto non è affiliato né approvato da Undead Labs, Microsoft o Nexus Mods.
