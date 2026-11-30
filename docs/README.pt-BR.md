# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · **Português (Brasil)** · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Um gerenciador de mods para **State of Decay 2** no Windows e no Linux. Instale mods arrastando e soltando, defina a ordem de carregamento, veja os conflitos, troque de perfil e baixe do Nexus Mods com um clique.

![Meus mods, tema escuro](screenshots/mods-dark.png)

## Recursos

- **Instale** arquivos `.zip`, `.7z`, `.rar` ou `.pak` soltando-os na janela. Funcionam tanto mods pak quanto mods *cooked* soltos (`.uasset`); os arquivos cooked são colocados automaticamente nos caminhos reais do jogo.
- **Ordem de carregamento** arrastando as linhas. Quando dois mods alteram o mesmo arquivo, vence o que está mais abaixo na lista.
- **Conflitos**: veja qual mod sobrescreve cada arquivo, inclusive paks copiados à mão para o jogo.
- **Perfis**: mantenha vários conjuntos de mods e alterne entre eles.
- **Nexus Mods**: imagens, descrições, categorias, avisos de atualização e a aba Descobrir funcionam sem conta. *Entre com o Nexus Mods* (no seu navegador; o aplicativo nunca vê sua senha) para baixar e atualizar com um clique.
- **Seguro por padrão**: os mods ficam na biblioteca do gerenciador e são ligados ao jogo com hardlinks. Arquivos que o gerenciador não colocou nunca são excluídos; tudo o que precisar ser sobrescrito recebe backup antes.
- **16 idiomas**, escolhidos automaticamente pelo sistema, com tema claro, escuro ou do sistema.
- **Patch de fontes para mais idiomas**: as fontes do jogo não têm as letras turcas ğ ş ı İ nem a maioria das outras letras acentuadas. *Configurações → Suporte a idiomas* adiciona todo o latim estendido A (turco, polonês, tcheco, romeno, húngaro, croata e outros) às fontes do próprio jogo, no estilo de cada uma, e o instala como um mod que você pode desativar. Ele é criado a partir dos seus próprios arquivos do jogo, então nenhum arquivo de fonte é distribuído.

![Descobrir, tema claro](screenshots/discover-light.png)

## Download

Baixe a versão mais recente em [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Sistema | Arquivo |
|---|---|
| Windows 10/11 (64 bits) | `SoD2ModManager-<versão>-Setup.exe` |
| Windows 10/11, sem instalar | `SoD2ModManager-<versão>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<versão>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<versão>-1.x86_64.rpm` |
| Qualquer distribuição Linux | `SoD2-Mod-Manager_<versão>_amd64.AppImage` |

- O instalador do Windows não precisa de permissão de administrador e instala o Microsoft Edge WebView2 se ele estiver faltando (o zip portátil precisa dele já instalado, como em todo Windows 11). Os arquivos ainda não são assinados ([política de assinatura de código](../CODE_SIGNING_POLICY.md)), então o SmartScreen pode avisar na primeira execução: escolha *Mais informações* → *Executar assim mesmo*.
- No Linux, os pacotes `.deb` e `.rpm` instalam o WebKitGTK 4.1 como dependência; o AppImage traz o seu próprio.
- Cada versão é compilada pelo GitHub Actions e vem com `SHA256SUMS.txt`, um SBOM e atestados de build assinados: `sha256sum -c SHA256SUMS.txt --ignore-missing` ou `gh attestation verify <arquivo> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Uso

1. Inicie o jogo uma vez para que a pasta `Saved` exista e depois abra o SoD2 Mod Manager. As pastas do jogo e `Saved` são detectadas automaticamente e podem ser alteradas nas *Configurações*.
2. Solte arquivos de mods na janela ou clique em **Adicionar mod**. Arquivos baixados do Nexus Mods são vinculados automaticamente à página do mod.
3. Arraste as linhas para definir a ordem e use os interruptores para ativar ou desativar mods. Faça mudanças com o jogo fechado.
4. Para baixar com um clique, abra *Configurações → Conta do Nexus Mods*, clique em **Entrar com o Nexus Mods**, permita o acesso na página do Nexus Mods que abre no seu navegador e ative a opção `nxm://`. (O login será ativado assim que o Nexus Mods registrar o aplicativo; até lá, baixe os mods no site e solte-os no aplicativo.)
   - **Contas Premium**: os botões *Baixar* e *Atualizar* instalam os mods diretamente.
   - **Contas gratuitas**: a página do mod no Nexus abre; clique em **Mod Manager Download** e o mod é instalado automaticamente. O Nexus Mods não permite downloads diretos para contas gratuitas.

| | Windows | Linux (Steam com Proton) |
|---|---|---|
| Onde os mods são colocados | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Biblioteca e configurações | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Login do Nexus Mods (só o token de atualização) | Gerenciador de Credenciais do Windows | um arquivo que só o seu usuário pode ler |

Mods pak são colocados como `Saved/Paks/NNN-nome_P.pak` (NNN é a posição na lista) e mods cooked em `Saved/Cooked/WindowsNoEditor/`.

## Limitações

- Mods que precisam de um *integration pak* (por exemplo, WWCC) ainda precisam do [State of Decay 2 Mod Manager do Heilos](https://www.nexusmods.com/stateofdecay2/mods/96) para criá-lo.
- A regra de ordem de carregamento segue a prioridade de paks da Unreal Engine 4; presume-se que arquivos cooked soltos vencem os paks.
- O patch de fontes só adiciona letras para idiomas de escrita latina; ele não traduz o jogo. Crie de novo depois de uma atualização do jogo.

## Segurança e privacidade

- Sem telemetria e sem servidor próprio: o aplicativo só se comunica com o Nexus Mods. [PRIVACY.md](../PRIVACY.md) lista cada conexão e cada arquivo que ele usa.
- Como o aplicativo protege você e como relatar um problema: [SECURITY.md](../SECURITY.md). Assinatura de código: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Licenças dos componentes: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- As mudanças de cada versão: [CHANGELOG.md](../CHANGELOG.md).

## Compilar a partir do código-fonte

O aplicativo é escrito em Rust com [Tauri 2](https://tauri.app). É preciso ter o conjunto de ferramentas estável do Rust.

- Windows: `./build-windows.ps1` compila o aplicativo e, com o Inno Setup 6 instalado, o instalador em `dist/<version>/`.
- Pacotes Linux no Windows: inicie o Docker Desktop e execute `./build-linux.ps1`.
- Pacotes Linux no Linux: `installer/linux/build.sh` (precisa de `cargo install tauri-cli --version 2.13.0 --locked` e dos pacotes de desenvolvimento do WebKitGTK 4.1 listados em `installer/linux/Dockerfile`).
- Testes: `cargo test`.

## Traduções

Os textos da interface ficam em `ui/locales/<idioma>.json`. Para adicionar ou melhorar um idioma, copie `en.json`, traduza os valores e mantenha cada `{marcador}`; o `cargo test` verifica se todos os arquivos têm as mesmas chaves. Novos idiomas são adicionados em `LANGS`, no início de `ui/app.js`.

## Licença

[Licença Apache 2.0](../LICENSE). Este projeto não é afiliado nem endossado pela Undead Labs, pela Microsoft ou pelo Nexus Mods.
