# Privacy

SoD2 Mod Manager runs on your computer. It has no telemetry, no analytics, no ads and no server of its own: the developer receives no data from it. The only service it talks to is Nexus Mods, and only for the features listed below.

This page describes version 2.2.0 and later.

## Network connections

| To | When | What is sent |
|---|---|---|
| `api.nexusmods.com` (GraphQL v2, HTTPS) | At start-up for installed mods whose Nexus information is older than six hours; when you link a mod, press *Refresh* or browse *Discover* | Mod numbers and your Discover search text. No account data. |
| `api.nexusmods.com` (REST v1, HTTPS) | Only while you are signed in: after sign-in and at start-up (account name, Premium status, avatar), and when you download or update a mod (file information, download link) | Your access token in the `Authorization` header, the mod and file numbers, and for free accounts the one-time download key from the website's *Mod Manager Download* link |
| `users.nexusmods.com` (HTTPS) | When you sign in (exchanging the sign-in code for tokens); while signed in, at start-up and whenever the app needs your account after the access token expired (it lasts about six hours) to refresh it; when you sign out (revoking the tokens) | The OAuth client ID, the sign-in code with its PKCE verifier, or the token being refreshed or revoked |
| The download server Nexus Mods names (HTTPS only) | When you download a mod | A normal file download |
| Nexus Mods image servers (HTTPS) | When mod pictures or your avatar are shown | A normal image request |
| `127.0.0.1:24816` (this computer only) | During sign-in, for at most ten minutes | Your browser returns the sign-in code to the app. The listener accepts connections from this computer only. |

Every request to Nexus Mods identifies the app with `User-Agent: SoD2ModManager/<version>`, `Application-Name` and `Application-Version`, as Nexus Mods' [API Acceptable Use Policy](https://help.nexusmods.com/article/114-api-acceptable-use-policy) asks.

Links you click open in your own browser, where the website's own privacy policy applies ([Nexus Mods privacy policy](https://help.nexusmods.com/article/20-privacy-policy)).

The Windows installer runs Microsoft's WebView2 installer only if the WebView2 Runtime is missing; it downloads the runtime from Microsoft. The app's window uses the WebView2 Runtime (Windows) or WebKitGTK (Linux); their own data handling is described in [Microsoft's privacy statement](https://privacy.microsoft.com/privacystatement) and by your Linux distribution.

## Your Nexus Mods account

- You sign in on the Nexus Mods website in your browser ("Sign in with Nexus Mods", OAuth 2.0 with PKCE). The app never sees your password.
- The app keeps only the **refresh token**, in the **Windows Credential Manager** (a generic credential named `SoD2ModManager/nexus-oauth`, protected by your Windows account) or on Linux in `~/.local/share/sod2-mod-manager/nexus-oauth.token`, a file only your user can read (mode 600). Access tokens, your account name and avatar are kept in memory only.
- *Sign out* deletes the stored token and asks Nexus Mods to revoke the app's tokens. You can also revoke the app at any time on [users.nexusmods.com/oauth/authorized_applications](https://users.nexusmods.com/oauth/authorized_applications).
- Versions before 2.2.0 stored a personal API key in the same places. Version 2.2.0 deletes that key from this computer on its first start. The key itself stays valid on Nexus Mods until you reset it there.

## Files and settings on your computer

| What | Where |
|---|---|
| Mod library, profiles, settings, deployment list, backups, cached Nexus mod information | Windows: `%LOCALAPPDATA%\SoD2ModManager`; Linux: `~/.local/share/sod2-mod-manager` |
| Mods placed in the game | The game's `Saved/Paks` and `Saved/Cooked/WindowsNoEditor` folders. Files the manager didn't place are never deleted; a file that has to be overwritten is moved to the backups first. |
| Read only | The game folder (to read the game's pak files for conflicts, cooked file placement and the font patch, and to start the game), the mod files you add, Steam's library list |
| Temporary files | Your system's temporary folder while an archive is extracted or a download runs; removed afterwards |
| Window cache of the web view | Windows: `%LOCALAPPDATA%\com.sod2modmanager.desktop` |
| `nxm://` link handling (only when you turn it on) | Windows: `HKEY_CURRENT_USER\Software\Classes\nxm` (the previous handler is remembered and restored when you turn it off); Linux: `~/.local/share/applications/sod2-mod-manager-nxm.desktop` and the `xdg-mime` default |

Nothing is written outside these places. The installer needs no administrator rights.

## Removing everything

- *Settings → Nexus Mods account → Sign out*, or revoke the app on the Nexus Mods website.
- When uninstalling on Windows, answer *Yes* to the question about removing the mods and the library: the manager takes its files out of the game and deletes its library, settings and stored sign-in.
- On Linux, or for the portable version: *Settings → Maintenance → Remove all mods from the game*, then delete the folder listed above.

## Questions

Open an issue on [GitHub](https://github.com/yusuf-toktas/StateOfDecay2ModManager/issues). Security problems: see [SECURITY.md](SECURITY.md).
