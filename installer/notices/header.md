# Third-party notices

SoD2 Mod Manager is licensed under the [Apache License 2.0](LICENSE). It is built from the components below, which keep their own licenses. This file ships with every release (installer, portable zip) and is regenerated for each version with `installer/notices/generate.sh`.

## Components that are not Rust crates

| Component | Where | License / terms |
|---|---|---|
| [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) bootstrapper (`MicrosoftEdgeWebview2Setup.exe`, signed by Microsoft) | Windows installer; only run when the runtime is missing | [Microsoft Edge WebView2 distribution terms](https://developer.microsoft.com/microsoft-edge/webview2/#download) |
| [Inno Setup](https://jrsoftware.org/isinfo.php) 6 (setup and uninstall program) | Windows installer | [Inno Setup License](https://jrsoftware.org/files/is/license.txt) |
| Inno Setup Chinese (Simplified/Traditional) translations from [jrsoftware/issrc](https://github.com/jrsoftware/issrc/tree/main/Files/Languages) | Windows installer texts | Inno Setup License |
| WebKitGTK, GTK 3, GLib, libsoup and the other system libraries of Ubuntu 22.04 | Linux AppImage only (the .deb and .rpm use the system's copies) | Mostly LGPL-2.1-or-later; sources: [packages.ubuntu.com/jammy](https://packages.ubuntu.com/jammy/) (e.g. [webkit2gtk](https://launchpad.net/ubuntu/+source/webkit2gtk), [gtk+3.0](https://launchpad.net/ubuntu/+source/gtk+3.0), [glib2.0](https://launchpad.net/ubuntu/+source/glib2.0)) |
| [linuxdeploy](https://github.com/linuxdeploy/linuxdeploy) AppImage runtime | Linux AppImage | MIT |

The font patch contains no fonts: it is built on the player's computer from the game's own files, which stay the property of their owners.

