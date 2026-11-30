# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **Español** · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Un gestor de mods para **State of Decay 2** en Windows y Linux. Instala mods arrastrando y soltando, ajusta el orden de carga, revisa los conflictos, cambia de perfil y descarga desde Nexus Mods con un clic.

![Mis mods, tema oscuro](screenshots/mods-dark.png)

## Funciones

- **Instala** archivos `.zip`, `.7z`, `.rar` o `.pak` soltándolos en la ventana. Funcionan tanto los mods pak como los mods *cooked* sueltos (`.uasset`); los archivos cooked se colocan automáticamente en las rutas reales del juego.
- **Orden de carga** arrastrando las filas. Cuando dos mods cambian el mismo archivo, gana el que está más abajo en la lista.
- **Conflictos**: mira qué mod sobrescribe cada archivo, incluidos los paks que copiaste a mano en el juego.
- **Perfiles**: guarda varios conjuntos de mods y cambia entre ellos.
- **Nexus Mods**: imágenes, descripciones, categorías, avisos de actualización y la pestaña Descubrir funcionan sin cuenta. *Inicia sesión con Nexus Mods* (en tu navegador; la aplicación nunca ve tu contraseña) para descargar y actualizar con un clic.
- **Seguro por diseño**: los mods se quedan en la biblioteca del gestor y se enlazan al juego con enlaces duros. Los archivos que el gestor no colocó nunca se borran; todo lo que haya que sobrescribir se respalda antes.
- **16 idiomas**, elegidos automáticamente según tu sistema, con tema claro, oscuro o del sistema.
- **Parche de fuentes para más idiomas**: las fuentes del juego no tienen las letras turcas ğ ş ı İ ni la mayoría de las demás letras con diacríticos. *Ajustes → Compatibilidad de idiomas* añade todo el latín extendido A (turco, polaco, checo, rumano, húngaro, croata y más) a las fuentes del propio juego, con el estilo de cada una, y lo instala como un mod que puedes desactivar. Se crea a partir de tus propios archivos del juego, así que no se distribuye ningún archivo de fuente.

![Descubrir, tema claro](screenshots/discover-light.png)

## Descarga

Consigue la última versión en [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Sistema | Archivo |
|---|---|
| Windows 10/11 (64 bits) | `SoD2ModManager-<versión>-Setup.exe` |
| Windows 10/11, sin instalar | `SoD2ModManager-<versión>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<versión>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<versión>-1.x86_64.rpm` |
| Cualquier distribución Linux | `SoD2-Mod-Manager_<versión>_amd64.AppImage` |

- El instalador de Windows no necesita permisos de administrador e instala Microsoft Edge WebView2 si falta (el zip portable lo necesita ya instalado, como en todo Windows 11). Los archivos aún no están firmados ([política de firma de código](../CODE_SIGNING_POLICY.md)), así que SmartScreen puede avisar en el primer inicio: elige *Más información* → *Ejecutar de todas formas*.
- En Linux, los paquetes `.deb` y `.rpm` instalan WebKitGTK 4.1 como dependencia; el AppImage incluye el suyo.
- Cada versión se compila con GitHub Actions e incluye `SHA256SUMS.txt`, un SBOM y atestaciones de compilación firmadas: `sha256sum -c SHA256SUMS.txt --ignore-missing` o `gh attestation verify <archivo> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Uso

1. Inicia el juego una vez para que exista su carpeta `Saved` y luego abre SoD2 Mod Manager. Las carpetas del juego y `Saved` se detectan automáticamente y se pueden cambiar en *Ajustes*.
2. Suelta archivos de mods en la ventana o pulsa **Añadir mod**. Los archivos descargados de Nexus Mods se vinculan automáticamente con su página.
3. Arrastra las filas para ordenar y usa los interruptores para activar o desactivar mods. Haz los cambios con el juego cerrado.
4. Para descargar con un clic, abre *Ajustes → Cuenta de Nexus Mods*, pulsa **Iniciar sesión con Nexus Mods**, permite el acceso en la página de Nexus Mods que se abre en tu navegador y activa la opción `nxm://`. (El inicio de sesión se activará en cuanto Nexus Mods registre la aplicación; mientras tanto, descarga los mods en el sitio web y suéltalos en la aplicación).
   - **Cuentas Premium**: los botones *Descargar* y *Actualizar* instalan los mods directamente.
   - **Cuentas gratuitas**: se abre la página de Nexus del mod; pulsa allí **Mod Manager Download** y el mod se instala automáticamente. Nexus Mods no permite descargas directas a las cuentas gratuitas.

| | Windows | Linux (Steam con Proton) |
|---|---|---|
| Dónde se colocan los mods | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Biblioteca y ajustes | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Inicio de sesión de Nexus Mods (solo el token de actualización) | Administrador de credenciales de Windows | un archivo que solo tu usuario puede leer |

Los mods pak se colocan como `Saved/Paks/NNN-nombre_P.pak` (NNN es la posición en la lista) y los mods cooked en `Saved/Cooked/WindowsNoEditor/`.

## Limitaciones

- Los mods que necesitan un *integration pak* (por ejemplo, WWCC) siguen necesitando el [State of Decay 2 Mod Manager de Heilos](https://www.nexusmods.com/stateofdecay2/mods/96) para crearlo.
- La regla del orden de carga sigue la prioridad de paks de Unreal Engine 4; se asume que los archivos cooked sueltos ganan a los paks.
- El parche de fuentes solo añade letras para idiomas de escritura latina; no traduce el juego. Vuelve a crearlo tras una actualización del juego.

## Seguridad y privacidad

- Sin telemetría ni servidor propio: la aplicación solo se comunica con Nexus Mods. [PRIVACY.md](../PRIVACY.md) enumera cada conexión y cada archivo que toca.
- Cómo te protege la aplicación y cómo informar de un problema: [SECURITY.md](../SECURITY.md). Firma de código: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Licencias de los componentes: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- Cambios de cada versión: [CHANGELOG.md](../CHANGELOG.md).

## Compilar desde el código fuente

La aplicación está escrita en Rust con [Tauri 2](https://tauri.app). Necesitas la cadena de herramientas estable de Rust.

- Windows: `./build-windows.ps1` compila la aplicación y, con Inno Setup 6 instalado, el instalador en `dist/<version>/`.
- Paquetes de Linux en Windows: inicia Docker Desktop y ejecuta `./build-linux.ps1`.
- Paquetes de Linux en Linux: `installer/linux/build.sh` (necesita `cargo install tauri-cli --version 2.13.0 --locked` y los paquetes de desarrollo de WebKitGTK 4.1 indicados en `installer/linux/Dockerfile`).
- Pruebas: `cargo test`.

## Traducciones

Los textos de la interfaz están en `ui/locales/<idioma>.json`. Para añadir o mejorar un idioma, copia `en.json`, traduce los valores y conserva cada `{marcador}`; `cargo test` comprueba que todos los archivos tengan las mismas claves. Los idiomas nuevos se añaden a `LANGS` al principio de `ui/app.js`.

## Licencia

[Licencia Apache 2.0](../LICENSE). Este proyecto no está afiliado ni respaldado por Undead Labs, Microsoft ni Nexus Mods.
