<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Logotipo do Tasklumen"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>Um gerenciador de tarefas para Windows que diz por que seu PC está lento.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Baixar para Windows"></a>
  <a href="https://tasklumen.pages.dev/pt/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Site: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="Versão mais recente"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11 e Windows 10, que ainda não foi testado">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="Licença MIT ou Apache 2.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português</b> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/pt/now.webp" width="800" alt="A primeira página, Agora: ela diz que o processador está ocupado e que Lanternfish Video é o aplicativo que o ocupa, com um botão que pede para ele fechar"></p>

O Tasklumen começa com uma conclusão: uma frase simples sobre o que deixa o PC lento, as medições que a sustentam e o que você pode fazer. Os números estão a um clique. Ele sugere, e você decide: ele nunca finaliza nem altera nada por conta própria.

> **Ainda sem assinatura.** Os programas ainda não têm assinatura de código: se o Controle Inteligente de Aplicativos (Smart App Control) estiver ativado no seu Windows 11, o Tasklumen provavelmente [não vai abrir](docs/INSTALL.md#the-first-start).

## O que ele faz

- **Diz o que está acontecendo.** Memória cheia, um disco que não dá conta, um processador que fica mais lento por causa do calor, uma atualização em segundo plano. Quando não há uma causa clara, ele diz isso.
- **Olha para trás.** O que deixou o PC lento dez minutos atrás, ou na terça-feira passada? Ele mostra cada vez que algo deixou o PC lento, com o que o Tasklumen disse na hora.
- **Tem todas as páginas do Gerenciador de Tarefas:** processos, desempenho, histórico de aplicativos, aplicativos de inicialização, usuários, detalhes e serviços.
- **Encontra o culpado** que mantém um arquivo ou uma pasta em uso, ou que usa uma porta de rede.
- **Pergunta antes de finalizar qualquer coisa.** “Pedir para fechar” vem primeiro; “Finalizar tarefa” diz o que será perdido.
- **Fica no seu PC.** O histórico de 30 dias é seu: em Configurações você o desativa ou exclui. Um valor que ele não consegue ler aparece como ausente, nunca como zero, e ele não instala nenhum driver.

<p align="center">
  <img src="docs/images/pt/processes.webp" width="32%" alt="Processos, com a memória de cada aplicativo em uma barra">
  <img src="docs/images/pt/performance.webp" width="32%" alt="Desempenho no último minuto">
  <img src="docs/images/pt/history.webp" width="32%" alt="O que cada aplicativo usou nos últimos sete dias">
</p>
<p align="center"><sub>As imagens mostram o modo de demonstração: um PC fictício com aplicativos fictícios.<br><a href="https://tasklumen.pages.dev/pt/#demo">Experimentar no navegador</a></sub></p>

<details>
<summary><b>Tudo o mais que ele faz</b></summary>

- **Ctrl+K** encontra um aplicativo, uma página, um serviço ou um comando por uma parte do nome. Todo o resto da janela também funciona pelo teclado: Tab, as setas e Enter.
- **Para quando você quer ler.** Em Configurações você escolhe com que frequência os números mudam, ou os pausa; F5 mede na hora.
- **Fica na área de notificação**, se você quiser: o ícone mostra o quanto o processador está ocupado e acende quando algo deixa o PC lento. Um clique mostra o que é, sem a janela inteira. Ctrl+Alt+Esc abre a janela. Ele também pode iniciar com o Windows.
- **Um widget** mostra o mesmo na frente das suas outras janelas, se você o ativar: pequeno, médio ou grande, e onde você o colocar.
- **Responde também no terminal:** `tl why` mostra a mesma frase, `tl history` o que deixou o PC lento antes, `tl ps` o que usa mais agora, e `--json` entrega cada um deles a um script. `tl doctor` diz o que pode ser lido neste PC, para um relato de problema, e `tl record` registra dois minutos sem os nomes dos seus aplicativos. Veja [a linha de comando](docs/COMMAND_LINE.md).
- **Responde ao seu assistente de IA**, se você permitir: `tl mcp` conecta um assistente que fale o Model Context Protocol, para que você possa perguntar a ele por que o PC está lento. Ele só lê, e fica desativado até você ativar.
- **Grava um minuto** enquanto o PC parece lento, se o motivo não estiver claro. Você salva a gravação como arquivo para quem for ajudar você; os nomes dos seus aplicativos não aparecem nela, e nada é enviado.
- **Inicia e para serviços**, e ativa ou desativa aplicativos que iniciam para todos os usuários, na cópia que o instalador instalou para todos. Isso passa pelo serviço opcional do Tasklumen, depois de uma única aprovação no Windows, que vale até você sair do Tasklumen.
- **Abre com Ctrl+Shift+Esc**, se você quiser: na cópia para todos os usuários, Configurações > Gerenciador de Tarefas faz o Windows abrir o Tasklumen no lugar do Gerenciador de Tarefas. Ctrl+Alt+Esc não precisa de nenhuma alteração no Windows.
- **Fala inglês, hebraico, alemão, espanhol, francês, português, russo, chinês e japonês**, conforme o idioma de exibição do Windows. Em hebraico, as janelas são lidas da direita para a esquerda.

</details>

## Instalar

O Tasklumen é feito para o Windows 11 e para o Windows 10 22H2, x64 e ARM64. Os testes automatizados são executados no Windows 11 e no Windows Server 2025. No Windows 10 ninguém o testou ainda; se você experimentar lá, [conte para nós](https://github.com/solvaris-studio/tasklumen/issues) como foi.

**Se o Controle Inteligente de Aplicativos estiver ativado, o Tasklumen provavelmente não vai abrir**, porque os programas ainda não têm assinatura de código. O Windows 11 não permite abrir exceção para um único programa. Espere por uma versão assinada e não desative a proteção por nossa causa. Em outros PCs, o Windows mostra um aviso [na primeira vez que você abre o programa](docs/INSTALL.md#the-first-start).

Baixe o instalador ou o ZIP portátil da [versão mais recente](https://github.com/solvaris-studio/tasklumen/releases/latest). O instalador instala o Tasklumen para todos os usuários, ou só para você, sem administrador. Se você concordar, o Tasklumen procura uma versão nova uma vez por dia e só a instala quando você clica em “Instalar”. O documento [Instalar, verificar e remover](docs/INSTALL.md) explica como [verificar o que você baixou](docs/INSTALL.md#check-a-download) e como [remover o Tasklumen](docs/INSTALL.md#remove-it). [Política de assinatura de código](CODE_SIGNING.md).

## Compilar

Você precisa do Windows 10 22H2 ou do Windows 11 (x64 ou ARM64) e de:

- [Rust](https://rustup.rs). A versão certa é instalada no primeiro uso, veja `rust-toolchain.toml`.
- Visual Studio Build Tools com a carga de trabalho de C++ e um SDK do Windows. A compilação usa o `fxc.exe` do SDK para compilar os shaders.

```powershell
cargo run --profile quick -p tasklumen
```

## Documentação

Estes documentos estão em inglês, assim como os de instalação e de assinatura citados acima.

- [A linha de comando](docs/COMMAND_LINE.md), também para scripts
- [Arquitetura](docs/ARCHITECTURE.md): as partes e as regras entre elas
- [Como contribuir](CONTRIBUTING.md), [segurança](SECURITY.md) e [privacidade](PRIVACY.md)

A maior parte do código é escrita com ferramentas de IA. Uma pessoa decide o que entra e responde por isso. Cada alteração precisa passar em testes automatizados antes de ser incorporada.

<a id="license"></a>

## Licença

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), a que você preferir. `vendor/` contém cópias modificadas de dois crates do GPUI Fast, da Longbridge e da Zed Industries, sob Apache-2.0, com pequenas partes sob MIT; veja [vendor/README.md](vendor/README.md).

O Tasklumen é um projeto independente, sem vínculo com a Microsoft. Microsoft e Windows são marcas do grupo de empresas Microsoft.

<!-- solvaris-links:start -->

---

<p align="center">
  <b>Feito pela Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">Mais aplicativos, jogos e extensões</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  Este projeto é gratuito. Se ele ajuda você, é possível apoiar o desenvolvimento:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
