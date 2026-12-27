<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Tasklumen 徽标"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>这款 Windows 任务管理器会告诉你电脑为什么慢。</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="下载 Windows 版"></a>
  <a href="https://tasklumen.pages.dev/zh/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="网站: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="最新版本"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11，以及尚未测试的 Windows 10">
  <a href="#许可证"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="MIT 或 Apache 2.0 许可证"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/zh/now.webp" width="800" alt="“现在”页面：处理器繁忙，Lanternfish Video 占用最多，还有一个请求该应用关闭的按钮"></p>

Tasklumen 一打开就给出结论：用一句简单的话说明是什么拖慢了电脑，依据是什么，你可以怎么做。想看数字，点一下就有。它提出建议，由你决定：它绝不会自行结束或更改任何东西。

> **尚未签名**。这些程序还没有代码签名：如果你的 Windows 11 打开了“智能应用控制”（Smart App Control），Tasklumen 很可能[无法启动](docs/INSTALL.md#the-first-start)。

## 它能做什么

- **说明正在发生什么**。内存满了，磁盘跟不上，处理器因过热而降速，后台正在更新。没有明显原因时，它会直说。
- **回顾之前的情况**。十分钟前，或者上周二，是什么让电脑变慢的？它会显示电脑每一次被拖慢的情况，以及 Tasklumen 当时说的话。
- **任务管理器有的页面，它都有**：进程、性能、应用历史记录、启动应用、用户、详细信息和服务。
- **找出是谁占用**了文件或文件夹，或者在使用某个网络端口。
- **结束任何程序之前都会先问你**。首选是“请求关闭”；“结束任务”会说明将丢失什么。
- **数据留在你的电脑上**。30 天的历史记录属于你：可以在“设置”中关闭或删除。读取不到的值会显示为缺失，绝不会显示为零。它也不安装驱动程序。

<p align="center">
  <img src="docs/images/zh/processes.webp" width="32%" alt="进程，用条形显示每个应用的内存">
  <img src="docs/images/zh/performance.webp" width="32%" alt="最近一分钟的性能">
  <img src="docs/images/zh/history.webp" width="32%" alt="最近七天每个应用的使用情况">
</p>
<p align="center"><sub>图片显示的是演示模式：电脑和应用都是虚构的。<br><a href="https://tasklumen.pages.dev/zh/#demo">在浏览器中试用</a></sub></p>

<details>
<summary><b>它还能做的其他事情</b></summary>

- **Ctrl+K** 可以按名称的一部分查找应用、页面、服务或命令。窗口中的其他内容也都可以用键盘操作：Tab、方向键和 Enter。
- **想仔细看时，数字可以停下来**。在“设置”中可以选择数字多久更新一次，或者暂停更新；按 F5 立即测量。
- **留在通知区域**，如果你愿意：图标显示处理器的繁忙程度，有东西拖慢电脑时会亮起。单击图标就能看到原因，不必打开整个窗口。按 Ctrl+Alt+Esc 则打开整个窗口。它也可以随 Windows 启动。
- **小组件**打开后，会在其他窗口的最前面显示同样的内容：有小、中、大三种，可以拖到任意位置。
- **在终端中也能回答**：`tl why` 输出同一句话，`tl history` 显示之前是什么拖慢了电脑，`tl ps` 显示现在什么占用最多，加上 `--json` 就能把这些结果交给脚本。`tl doctor` 说明在这台电脑上能读取什么，供报告问题时使用；`tl record` 记录两分钟的情况，其中不含你的应用名称。请看[命令行文档](docs/COMMAND_LINE.md)。
- **回答你的 AI 助手**，如果你允许：`tl mcp` 可以连接支持 Model Context Protocol 的助手，这样你就能问它电脑为什么慢。它只能读取，而且在你打开之前是关闭的。
- **录制一分钟**，用于电脑让人觉得慢但原因不明的时候。你可以把录制内容保存为文件，交给帮助你的人；其中没有你的应用名称，也不会发送任何内容。
- **启动和停止服务**，以及切换为所有用户启动的应用，这需要安装程序为所有用户安装的副本。操作通过可选的 Tasklumen 服务进行，只需在 Windows 中批准一次，在 Tasklumen 退出之前一直有效。
- **用 Ctrl+Shift+Esc 打开**，如果你愿意：在为所有用户安装的副本中，可以通过“设置”>“任务管理器”让 Windows 打开 Tasklumen，而不是任务管理器。Ctrl+Alt+Esc 不需要更改 Windows 中的任何内容。
- **支持英语、希伯来语、德语、西班牙语、法语、葡萄牙语、俄语、中文和日语**，与 Windows 的显示语言一致。使用希伯来语时，窗口从右到左排列。

</details>

## 安装

Tasklumen 适用于 Windows 11 和 Windows 10 22H2，x64 和 ARM64。自动测试在 Windows 11 和 Windows Server 2025 上运行。还没有人在 Windows 10 上测试过它；如果你在那里试用了，请[告诉我们](https://github.com/solvaris-studio/tasklumen/issues)结果如何。

**如果“智能应用控制”已打开，Tasklumen 很可能无法启动**，因为这些程序还没有代码签名。Windows 11 不能为单个程序设置例外。请等待签名的版本，不要为了我们关闭这项保护。在其他电脑上，Windows 会在[第一次启动](docs/INSTALL.md#the-first-start)时发出警告。

请从[最新版本](https://github.com/solvaris-studio/tasklumen/releases/latest)下载安装程序或便携版 ZIP。安装程序可以为所有用户安装 Tasklumen，也可以仅为你自己安装，不需要管理员。如果你同意，Tasklumen 会每天查找一次新版本，只有在你按下“安装”时才会安装。[安装、检查和卸载](docs/INSTALL.md)说明了怎样[检查下载的文件](docs/INSTALL.md#check-a-download)以及怎样[卸载 Tasklumen](docs/INSTALL.md#remove-it)。另请参阅[代码签名政策](CODE_SIGNING.md)。

## 自行构建

你需要 Windows 10 22H2 或 Windows 11（x64 或 ARM64），以及：

- [Rust](https://rustup.rs)。第一次使用时会自动安装正确的版本，见 `rust-toolchain.toml`。
- Visual Studio 生成工具，包含 C++ 工作负荷和 Windows SDK。构建时会使用 SDK 中的 `fxc.exe` 编译着色器。

```powershell
cargo run --profile quick -p tasklumen
```

## 文档

这些文档都是英文的。

- [命令行](docs/COMMAND_LINE.md)，也适用于脚本
- [架构](docs/ARCHITECTURE.md)：各个部分以及它们之间的规则
- [参与贡献](CONTRIBUTING.md)、[安全](SECURITY.md)和[隐私](PRIVACY.md)

大部分代码是用 AI 工具编写的。由一个人决定采纳哪些内容，并为此负责。每项更改都必须通过自动测试才能合并。

## 许可证

[MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)，由你选择。`vendor/` 中是 GPUI Fast 的两个 crate 的修改版，由 Longbridge 和 Zed Industries 开发，采用 Apache-2.0 许可证，其中一小部分采用 MIT 许可证；见 [vendor/README.md](vendor/README.md)。

Tasklumen 是独立项目，与 Microsoft 没有关联。Microsoft 和 Windows 是 Microsoft 集团公司的商标。

<!-- solvaris-links:start -->

---

<p align="center">
  <b>由 Solvaris 制作</b><br>
  <a href="https://solvaris-website.pages.dev/">更多应用、游戏和扩展</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  这个项目是免费的。如果它对你有帮助，你可以支持它的开发：
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
