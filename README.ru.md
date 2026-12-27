<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Логотип Tasklumen"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>Диспетчер задач для Windows, который говорит, почему тормозит компьютер.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Скачать для Windows"></a>
  <a href="https://tasklumen.pages.dev/ru/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Сайт: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="Newest version"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11, and Windows 10, which is not tested yet">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="MIT or Apache 2.0 license"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <b>Русский</b> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/ru/now.webp" width="800" alt="Первая страница: процессор занят, больше всего его использует Lanternfish Video, и есть кнопка, которая попросит это приложение закрыться"></p>

Tasklumen начинает с вывода: одно простое предложение о том, что замедляет компьютер, данные, на которых оно основано, и что можно сделать. До чисел один щелчок. Он предлагает, а решаете вы: сам он никогда ничего не завершает и не меняет.

> **Пока не подписан.** У программ ещё нет подписи кода: если в вашей Windows 11 включено «Интеллектуальное управление приложениями» (Smart App Control), Tasklumen, скорее всего, [не запустится](docs/INSTALL.md#the-first-start).

## Что он умеет

- **Говорит, что происходит.** Заполненная память, диск, который не успевает, процессор, который замедляется из-за нагрева, обновление в фоне. Если явной причины нет, он так и скажет.
- **Помнит, что было раньше.** Что замедляло компьютер десять минут назад или в прошлый вторник? Он показывает каждый такой случай и то, что Tasklumen тогда сказал.
- **Содержит все страницы Диспетчера задач:** процессы, производительность, журнал приложений, автозагрузка, пользователи, подробности и службы.
- **Находит виновника,** который держит открытым файл или папку или использует сетевой порт.
- **Спрашивает, прежде чем что-то завершить.** Сначала идёт «Попросить закрыться», а «Снять задачу» предупреждает, что пропадёт.
- **Остаётся на вашем компьютере.** Журнал за 30 дней принадлежит вам: в Параметрах его можно выключить или удалить. Если значение не удаётся прочитать, видно, что его нет, и нуля вместо него не будет. Драйверов Tasklumen не устанавливает.

<p align="center">
  <img src="docs/images/ru/processes.webp" width="32%" alt="Процессы: память каждого приложения показана полосой">
  <img src="docs/images/ru/performance.webp" width="32%" alt="Производительность за последнюю минуту">
  <img src="docs/images/ru/history.webp" width="32%" alt="Что использовало каждое приложение за последние семь дней">
</p>
<p align="center"><sub>На снимках демонстрационный режим: компьютер и приложения вымышленные.<br><a href="https://tasklumen.pages.dev/ru/#demo">Попробовать в браузере</a></sub></p>

<details>
<summary><b>Всё остальное, что он умеет</b></summary>

- **Ctrl+K** находит приложение, страницу, службу или команду по части названия. Всё остальное в окне тоже работает с клавиатуры: Tab, стрелки и Enter.
- **Стоит на месте, когда вы хотите прочитать.** В Параметрах можно задать, как часто меняются числа, или остановить их; F5 измеряет сразу.
- **Остаётся в области уведомлений,** если вы этого хотите: значок показывает загрузку процессора и загорается, когда что-то замедляет компьютер. Щелчок показывает, что именно, не открывая всё окно. Его открывает Ctrl+Alt+Esc. Ещё Tasklumen может запускаться вместе с Windows.
- **Виджет** показывает то же самое поверх других окон, если его включить: маленький, средний или большой, в любом месте, куда вы его перетащите.
- **Отвечает и в терминале:** `tl why` выводит то же предложение, `tl history` — что замедляло компьютер раньше, `tl ps` — что сейчас нагружает его больше всего, а с `--json` каждый ответ можно передать скрипту. `tl doctor` сообщает, что удаётся прочитать на этом компьютере, для сообщения о проблеме, а `tl record` записывает две минуты без названий ваших приложений. Подробнее: [командная строка](docs/COMMAND_LINE.md).
- **Отвечает вашему ИИ-помощнику,** если вы разрешите: `tl mcp` подключает помощника, который поддерживает Model Context Protocol, и вы можете спросить у него, почему тормозит компьютер. Доступ только на чтение, и он выключен, пока вы его не включите.
- **Записывает минуту,** пока компьютер тормозит, если причина неясна. Вы сохраняете её в файл для того, кто вам помогает; названий ваших приложений в нём нет, и ничего не отправляется.
- **Запускает и останавливает службы** и переключает приложения, которые запускаются для всех пользователей, в копии, установленной для всех пользователей. Это делает необязательная служба Tasklumen после одного разрешения Windows, которое действует, пока Tasklumen не закроется.
- **Открывается по Ctrl+Shift+Esc,** если хотите: в копии для всех пользователей в разделе Параметры > Диспетчер задач можно сделать так, чтобы Windows открывала Tasklumen вместо Диспетчера задач. Для Ctrl+Alt+Esc в Windows ничего менять не нужно.
- **Говорит на английском, иврите, немецком, испанском, французском, португальском, русском, китайском и японском,** смотря какой язык интерфейса выбран в Windows. На иврите окна читаются справа налево.

</details>

## Установка

Tasklumen сделан для Windows 11 и для Windows 10 22H2, x64 и ARM64. Автоматические тесты выполняются на Windows 11 и Windows Server 2025. На Windows 10 его ещё никто не проверял; если попробуете там, пожалуйста, [расскажите нам](https://github.com/solvaris-studio/tasklumen/issues), как всё прошло.

**Если включено «Интеллектуальное управление приложениями» (Smart App Control), Tasklumen, скорее всего, не запустится,** потому что у программ ещё нет подписи кода. В Windows 11 нельзя сделать исключение для одной программы. Пожалуйста, дождитесь подписанной версии и не отключайте защиту ради нас. На других компьютерах Windows предупреждает при [первом запуске](docs/INSTALL.md#the-first-start).

Скачайте установщик или портативный ZIP со страницы [последнего выпуска](https://github.com/solvaris-studio/tasklumen/releases/latest). Установщик ставит Tasklumen для всех пользователей или только для вас, без администратора. Если вы согласитесь, Tasklumen будет раз в день искать новую версию и устанавливать её, только когда вы нажмёте «Установить». В документе [Установка, проверка и удаление](docs/INSTALL.md) написано, как [проверить загруженный файл](docs/INSTALL.md#check-a-download) и как [удалить Tasklumen](docs/INSTALL.md#remove-it). Есть и [политика подписи кода](CODE_SIGNING.md).

## Сборка

Нужны Windows 10 22H2 или Windows 11 (x64 или ARM64), а также:

- [Rust](https://rustup.rs). Нужная версия установится при первом использовании, см. `rust-toolchain.toml`.
- Visual Studio Build Tools с рабочей нагрузкой C++ и Windows SDK. Сборка компилирует шейдеры с помощью `fxc.exe` из SDK.

```powershell
cargo run --profile quick -p tasklumen
```

## Документация

Эти и другие документы, на которые ведут ссылки с этой страницы, написаны на английском.

- [Командная строка](docs/COMMAND_LINE.md), в том числе для скриптов
- [Архитектура](docs/ARCHITECTURE.md): части программы и правила между ними
- [Участие в разработке](CONTRIBUTING.md), [безопасность](SECURITY.md) и [конфиденциальность](PRIVACY.md)

Большая часть кода написана с помощью инструментов ИИ. Что войдёт в проект, решает один человек, и он за это отвечает. Каждое изменение должно пройти автоматические тесты, прежде чем его примут.

<a id="license"></a>

## Лицензия

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE), на ваш выбор. В `vendor/` лежат изменённые копии двух крейтов GPUI Fast, авторы которых — Longbridge и Zed Industries. Они под лицензией Apache-2.0, небольшие части под MIT; см. [vendor/README.md](vendor/README.md).

Tasklumen — независимый проект, не связанный с Microsoft. Microsoft и Windows — товарные знаки группы компаний Microsoft.

<!-- solvaris-links:start -->

---

<p align="center">
  <b>Сделано в Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">Другие приложения, игры и расширения</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  Проект бесплатный. Если он вам помогает, вы можете поддержать его разработку:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
