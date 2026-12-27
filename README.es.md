<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Logotipo de Tasklumen"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>Un administrador de tareas para Windows que te dice por qué tu PC va lento.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Descargar para Windows"></a>
  <a href="https://tasklumen.pages.dev/es/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Sitio web: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="Versión más reciente"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11, y Windows 10, donde aún no se ha probado">
  <a href="#licencia"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="Licencia MIT o Apache 2.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/es/now.webp" width="800" alt="La primera página dice que el procesador está ocupado y que Lanternfish Video es la que más lo usa, con un botón que pide a la aplicación que se cierre"></p>

Tasklumen empieza por la conclusión: una frase clara sobre qué ralentiza el PC, en qué se basa y qué puedes hacer. Los números están a un clic. Tasklumen propone y tú decides: nunca finaliza ni cambia nada por su cuenta.

> **Aún sin firmar.** Los programas todavía no tienen firma de código: si el Control inteligente de aplicaciones (Smart App Control) está activado en tu Windows 11, lo más probable es que Tasklumen [no se inicie](docs/INSTALL.md#the-first-start).

## Qué hace

- **Dice qué está pasando.** Memoria llena, un disco que no da abasto, un procesador que baja su velocidad por el calor, una actualización en segundo plano. Cuando no hay una causa clara, lo dice.
- **Mira atrás.** ¿Qué ralentizó el PC hace diez minutos, o el martes pasado? Muestra cada vez que algo lo ralentizó y lo que Tasklumen dijo entonces.
- **Tiene todas las páginas del Administrador de tareas:** procesos, rendimiento, historial de aplicaciones, aplicaciones de arranque, usuarios, detalles y servicios.
- **Encuentra al culpable** de que un archivo o una carpeta sigan abiertos, o de que un puerto de red esté en uso.
- **Pregunta antes de finalizar nada.** Primero está «Pedir que se cierre»; «Finalizar tarea» dice qué se va a perder.
- **Se queda en tu PC.** El historial de 30 días es tuyo: en Configuración puedes desactivarlo o eliminarlo. Un valor que no puede leer aparece como no disponible, nunca como cero, y no instala ningún controlador.

<p align="center">
  <img src="docs/images/es/processes.webp" width="32%" alt="Procesos, con la memoria de cada aplicación como una barra">
  <img src="docs/images/es/performance.webp" width="32%" alt="Rendimiento en el último minuto">
  <img src="docs/images/es/history.webp" width="32%" alt="Lo que usó cada aplicación en los últimos siete días">
</p>
<p align="center"><sub>Las imágenes muestran el modo de demostración: un PC inventado con aplicaciones inventadas.<br><a href="https://tasklumen.pages.dev/es/#demo">Probar en el navegador</a></sub></p>

<details>
<summary><b>Todo lo demás que puede hacer</b></summary>

- **Ctrl+K** encuentra una aplicación, una página, un servicio o un comando por una parte de su nombre. Todo lo demás de la ventana también funciona con el teclado: Tab, las flechas y Entrar.
- **Se queda quieto cuando quieres leer.** En Configuración eliges cada cuánto cambian los números, o los pausas; F5 mide al momento.
- **Se queda en la bandeja**, si quieres: el icono muestra lo ocupado que está el procesador y se ilumina cuando algo ralentiza el PC. Un clic muestra qué es, sin la ventana completa. Ctrl+Alt+Esc abre la ventana. También puede iniciarse con Windows.
- **Un widget** muestra lo mismo delante de las demás ventanas, si lo activas: pequeño, mediano o grande, y donde lo arrastres.
- **También responde en un terminal:** `tl why` escribe la misma frase, `tl history` lo que ralentizó el PC antes, `tl ps` qué aplicaciones usan más ahora, y `--json` da cada resultado a un script. `tl doctor` dice qué se puede leer en este PC, para informar de un problema, y `tl record` registra dos minutos sin los nombres de tus aplicaciones. Más en [la línea de comandos](docs/COMMAND_LINE.md).
- **Responde a tu asistente de IA**, si lo permites: `tl mcp` conecta uno que hable el Model Context Protocol, para que puedas preguntarle por qué el PC va lento. Solo lee, y está desactivado hasta que lo actives.
- **Graba un minuto** mientras el PC va lento, si el motivo no está claro. Lo guardas como archivo para quien te ayude; en él no aparecen los nombres de tus aplicaciones, y no se envía nada.
- **Inicia y detiene servicios**, y activa o desactiva aplicaciones que se inician para todos los usuarios, en la copia que el programa de instalación instaló para todos. Lo hace a través del servicio opcional de Tasklumen, tras una sola aprobación de Windows que dura hasta que sales de Tasklumen.
- **Se abre con Ctrl+Mayús+Esc**, si quieres: en la copia para todos los usuarios, Configuración > Administrador de tareas hace que Windows abra Tasklumen en lugar del Administrador de tareas. Ctrl+Alt+Esc no necesita ningún cambio en Windows.
- **Habla inglés, hebreo, alemán, español, francés, portugués, ruso, chino y japonés**, según el idioma en que se muestra Windows. En hebreo, sus ventanas se leen de derecha a izquierda.

</details>

## Instalación

Tasklumen está hecho para Windows 11 y para Windows 10 22H2, x64 y ARM64. Las pruebas automáticas se ejecutan en Windows 11 y en Windows Server 2025. En Windows 10 aún no lo ha probado nadie; si lo pruebas ahí, [cuéntanos](https://github.com/solvaris-studio/tasklumen/issues) cómo fue.

**Si el Control inteligente de aplicaciones está activado, lo más probable es que Tasklumen no se inicie**, porque los programas aún no tienen firma de código. Windows 11 no permite hacer una excepción para un solo programa. Espera a una versión firmada y no desactives la protección por nosotros. En los demás PC, Windows avisa en [el primer inicio](docs/INSTALL.md#the-first-start).

Descarga el programa de instalación o el ZIP portátil de la [versión más reciente](https://github.com/solvaris-studio/tasklumen/releases/latest). El programa de instalación instala Tasklumen para todos los usuarios, o solo para ti sin necesidad de un administrador. Si aceptas, Tasklumen busca una versión nueva una vez al día, y solo la instala cuando presionas «Instalar». [Instalar, comprobar y quitar](docs/INSTALL.md) explica cómo [comprobar una descarga](docs/INSTALL.md#check-a-download) y cómo [quitar Tasklumen](docs/INSTALL.md#remove-it). [Política de firma de código](CODE_SIGNING.md).

## Compilarlo

Necesitas Windows 10 22H2 o Windows 11 (x64 o ARM64) y:

- [Rust](https://rustup.rs). La versión correcta se instala la primera vez que se usa, consulta `rust-toolchain.toml`.
- Visual Studio Build Tools con la carga de trabajo de C++ y un Windows SDK. La compilación usa `fxc.exe` del SDK para compilar los sombreadores.

```powershell
cargo run --profile quick -p tasklumen
```

## Documentación

Estos documentos están en inglés:

- [La línea de comandos](docs/COMMAND_LINE.md), también para scripts
- [Arquitectura](docs/ARCHITECTURE.md): las partes y las reglas entre ellas
- [Contribuir](CONTRIBUTING.md), [seguridad](SECURITY.md) y [privacidad](PRIVACY.md)

La mayor parte del código está escrita con herramientas de IA. Una persona decide qué se incorpora y responde por ello. Cada cambio tiene que superar pruebas automáticas antes de incorporarse.

## Licencia

[MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE), la que prefieras. `vendor/` contiene copias modificadas de dos crates de GPUI Fast, de Longbridge y Zed Industries, con licencia Apache-2.0 y pequeñas partes con licencia MIT; consulta [vendor/README.md](vendor/README.md).

Tasklumen es un proyecto independiente y no está afiliado a Microsoft. Microsoft y Windows son marcas comerciales del grupo de empresas Microsoft.

<!-- solvaris-links:start -->

---

<p align="center">
  <b>Creado por Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">Más aplicaciones, juegos y extensiones</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  Este proyecto es gratis. Si te sirve, puedes apoyar su desarrollo:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
