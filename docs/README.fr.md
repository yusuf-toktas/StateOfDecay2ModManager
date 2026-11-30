# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · **Français** · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Un gestionnaire de mods pour **State of Decay 2** sous Windows et Linux. Installez des mods par glisser-déposer, réglez l'ordre de chargement, repérez les conflits, changez de profil et téléchargez depuis Nexus Mods en un clic.

![Mes mods, thème sombre](screenshots/mods-dark.png)

## Fonctionnalités

- **Installation** : déposez des fichiers `.zip`, `.7z`, `.rar` ou `.pak` sur la fenêtre. Les mods pak et les mods *cooked* libres (`.uasset`) fonctionnent ; les fichiers cooked sont placés automatiquement aux vrais chemins du jeu.
- **Ordre de chargement** par glisser-déposer des lignes. Quand deux mods modifient le même fichier, celui placé plus bas l'emporte.
- **Conflits** : voyez quel mod écrase quel fichier, y compris les paks copiés à la main dans le jeu.
- **Profils** : gardez plusieurs ensembles de mods et passez de l'un à l'autre.
- **Nexus Mods** : images, descriptions, catégories, badges de mise à jour et onglet Découvrir fonctionnent sans compte. *Connectez-vous avec Nexus Mods* (dans votre navigateur ; l'application ne voit jamais votre mot de passe) pour télécharger et mettre à jour en un clic.
- **Sûr par conception** : les mods restent dans la bibliothèque du gestionnaire et sont liés au jeu par des liens physiques. Les fichiers que le gestionnaire n'a pas placés ne sont jamais supprimés ; tout fichier à écraser est d'abord sauvegardé.
- **16 langues**, choisies automatiquement selon votre système, avec thème clair, sombre ou système.
- **Correctif de polices pour d'autres langues** : les polices du jeu n'ont pas les lettres turques ğ ş ı İ ni la plupart des autres lettres accentuées. *Paramètres → Prise en charge des langues* ajoute tout le latin étendu A (turc, polonais, tchèque, roumain, hongrois, croate et plus) aux polices du jeu, dans le style de chacune, et l'installe comme un mod que vous pouvez désactiver. Il est créé à partir de vos propres fichiers de jeu : aucun fichier de police n'est distribué.

![Découvrir, thème clair](screenshots/discover-light.png)

## Téléchargement

Récupérez la dernière version dans les [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Système | Fichier |
|---|---|
| Windows 10/11 (64 bits) | `SoD2ModManager-<version>-Setup.exe` |
| Windows 10/11, sans installation | `SoD2ModManager-<version>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<version>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<version>-1.x86_64.rpm` |
| Toute distribution Linux | `SoD2-Mod-Manager_<version>_amd64.AppImage` |

- L'installateur Windows ne demande pas de droits administrateur et installe Microsoft Edge WebView2 s'il manque (le zip portable a besoin qu'il soit déjà installé, comme sur tout Windows 11). Les fichiers ne sont pas encore signés ([politique de signature du code](../CODE_SIGNING_POLICY.md)), donc SmartScreen peut afficher un avertissement au premier lancement : choisissez *Informations complémentaires* → *Exécuter quand même*.
- Sous Linux, les paquets `.deb` et `.rpm` installent WebKitGTK 4.1 comme dépendance ; l'AppImage embarque le sien.
- Chaque version est compilée par GitHub Actions et fournie avec `SHA256SUMS.txt`, un SBOM et des attestations de build signées : `sha256sum -c SHA256SUMS.txt --ignore-missing` ou `gh attestation verify <fichier> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Utilisation

1. Lancez le jeu une fois pour que son dossier `Saved` existe, puis ouvrez SoD2 Mod Manager. Les dossiers du jeu et `Saved` sont détectés automatiquement et modifiables dans les *Paramètres*.
2. Déposez des archives de mods sur la fenêtre ou cliquez sur **Ajouter un mod**. Les fichiers téléchargés sur Nexus Mods sont liés automatiquement à leur page.
3. Faites glisser les lignes pour régler l'ordre et utilisez les interrupteurs pour activer ou désactiver les mods. Faites les modifications jeu fermé.
4. Pour les téléchargements en un clic, ouvrez *Paramètres → Compte Nexus Mods*, appuyez sur **Se connecter avec Nexus Mods**, autorisez l'accès sur la page Nexus Mods qui s'ouvre dans votre navigateur et activez l'option `nxm://`. (La connexion sera activée dès que Nexus Mods aura enregistré l'application ; d'ici là, téléchargez les mods sur le site et déposez-les dans l'application.)
   - **Comptes Premium** : les boutons *Télécharger* et *Mettre à jour* installent les mods directement.
   - **Comptes gratuits** : la page Nexus du mod s'ouvre ; appuyez sur **Mod Manager Download** et le mod s'installe automatiquement. Nexus Mods n'autorise pas les téléchargements directs pour les comptes gratuits.

| | Windows | Linux (Steam avec Proton) |
|---|---|---|
| Emplacement des mods | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store : `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Bibliothèque et paramètres | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Connexion Nexus Mods (jeton d'actualisation uniquement) | Gestionnaire d'identification Windows | un fichier lisible uniquement par votre utilisateur |

Les mods pak sont placés sous la forme `Saved/Paks/NNN-nom_P.pak` (NNN = position dans la liste) et les mods cooked sous `Saved/Cooked/WindowsNoEditor/`.

## Limites

- Les mods qui nécessitent un *integration pak* (par exemple WWCC) ont toujours besoin du [State of Decay 2 Mod Manager de Heilos](https://www.nexusmods.com/stateofdecay2/mods/96) pour le créer.
- La règle d'ordre de chargement suit la priorité des paks d'Unreal Engine 4 ; on suppose que les fichiers cooked libres passent devant les paks.
- Le correctif de polices n'ajoute des lettres que pour les langues à écriture latine ; il ne traduit pas le jeu. Recréez-le après une mise à jour du jeu.

## Sécurité et confidentialité

- Aucune télémétrie et aucun serveur propre : l'application ne communique qu'avec Nexus Mods. [PRIVACY.md](../PRIVACY.md) liste chaque connexion et chaque fichier qu'elle touche.
- Comment l'application vous protège et comment signaler un problème : [SECURITY.md](../SECURITY.md). Signature du code : [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Licences des composants : [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- Les changements de chaque version : [CHANGELOG.md](../CHANGELOG.md).

## Compiler depuis les sources

L'application est écrite en Rust avec [Tauri 2](https://tauri.app). Il faut la chaîne d'outils Rust stable.

- Windows : `./build-windows.ps1` compile l'application et, si Inno Setup 6 est installé, l'installateur dans `dist/<version>/`.
- Paquets Linux depuis Windows : lancez Docker Desktop puis `./build-linux.ps1`.
- Paquets Linux sous Linux : `installer/linux/build.sh` (nécessite `cargo install tauri-cli --version 2.13.0 --locked` et les paquets de développement WebKitGTK 4.1 listés dans `installer/linux/Dockerfile`).
- Tests : `cargo test`.

## Traductions

Les textes de l'interface se trouvent dans `ui/locales/<langue>.json`. Pour ajouter ou améliorer une langue, copiez `en.json`, traduisez les valeurs et conservez chaque `{espace_réservé}` ; `cargo test` vérifie que tous les fichiers ont les mêmes clés. Les nouvelles langues s'ajoutent à `LANGS` en haut de `ui/app.js`.

## Licence

[Licence Apache 2.0](../LICENSE). Ce projet n'est ni affilié ni approuvé par Undead Labs, Microsoft ou Nexus Mods.
