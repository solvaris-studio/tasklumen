<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Tasklumen のロゴ"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>PC が遅い理由を伝える、Windows 用タスク マネージャー。</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Windows 用をダウンロード"></a>
  <a href="https://tasklumen.pages.dev/ja/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Web サイト: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="最新バージョン"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11 と、まだテストされていない Windows 10">
  <a href="#ライセンス"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="MIT または Apache 2.0 ライセンス"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b></p>

<p align="center"><img src="docs/images/ja/now.webp" width="800" alt="最初のページ「現在」: Lanternfish Video がプロセッサを多く使っていることを伝える文と、このアプリに終了を依頼するボタン"></p>

Tasklumen が最初に表示するのは結論です。PC を遅くしているものを伝えるわかりやすい一文と、その根拠、そしてできること。数値はクリック 1 つで見られます。Tasklumen は提案するだけで、決めるのはあなたです。勝手に何かを終了したり変更したりすることはありません。

> **まだ署名がありません。** プログラムにはまだコード署名がないため、Windows 11 でスマート アプリ コントロール (Smart App Control) がオンの場合、Tasklumen はおそらく[起動しません](docs/INSTALL.md#the-first-start)。

## できること

- **何が起きているかを伝えます。** メモリ不足、処理が追いつかないディスク、熱で遅くなるプロセッサ、バックグラウンドの更新。はっきりした原因がないときは、そのとおりに伝えます。
- **過去を振り返れます。** 10 分前や先週の火曜日に、PC を遅くしていたのは何だったのか。遅くなったときの記録を、そのとき Tasklumen が伝えたことと一緒に 1 件ずつ表示します。
- **タスク マネージャーのページがすべて揃っています。** プロセス、パフォーマンス、アプリの履歴、スタートアップ アプリ、ユーザー、詳細、サービス。
- **原因のアプリを見つけます。** ファイルやフォルダーを開いたままにしているアプリや、ネットワークのポートを使っているアプリがわかります。
- **終了する前に確認します。** 先に来るのは「終了を依頼」です。「タスクを終了する」では、何が失われるかを表示します。
- **データは PC の中にとどまります。** 30 日間の履歴はあなたのもので、[設定] でオフにしたり削除したりできます。読み取れない値は、ゼロではなく、読み取れないものとして表示します。ドライバーはインストールしません。

<p align="center">
  <img src="docs/images/ja/processes.webp" width="32%" alt="プロセス。アプリごとのメモリを棒で表示">
  <img src="docs/images/ja/performance.webp" width="32%" alt="直近 1 分間のパフォーマンス">
  <img src="docs/images/ja/history.webp" width="32%" alt="直近 7 日間の各アプリの使用量">
</p>
<p align="center"><sub>画像はデモ モードのものです。PC もアプリも架空のものです。<br><a href="https://tasklumen.pages.dev/ja/#demo">ブラウザーで試す</a></sub></p>

<details>
<summary><b>そのほかにできること</b></summary>

- **Ctrl+K** で、アプリ、ページ、サービス、コマンドを名前の一部から探せます。ウィンドウのほかの部分も、Tab、方向キー、Enter を使ってキーボードで操作できます。
- **読みたいときは止まります。** 数値の更新の速度を [設定] で選んだり、一時停止したりできます。F5 ですぐに測定します。
- **通知領域に残せます。** アイコンはプロセッサの忙しさを示し、何かが PC を遅くしていると点灯します。クリックすると、ウィンドウ全体を開かずに原因を確認できます。ウィンドウ全体は Ctrl+Alt+Esc で開きます。Windows と一緒に起動することもできます。
- **フローティング ウィジェット** をオンにすると、同じ内容をほかのウィンドウの手前に表示します。大きさは小、中、大から選べ、好きな場所にドラッグできます。
- **ターミナルでも答えます。** `tl why` は同じ文を、`tl history` は以前 PC を遅くしていたものを、`tl ps` は現在最も多く使っているものを表示します。`--json` を付けると、どれもスクリプトで使える形になります。`tl doctor` は、問題を報告するときのために、この PC で何を読み取れるかを表示します。`tl record` は、アプリの名前なしで 2 分間を記録します。詳しくは[コマンド ライン](docs/COMMAND_LINE.md)をご覧ください。
- **AI アシスタントに答えます (許可した場合)。** `tl mcp` で Model Context Protocol に対応したアシスタントを接続すると、PC が遅い理由をアシスタントに尋ねられます。読み取り専用で、オンにするまではオフです。
- **1 分間を記録します。** PC が遅く感じるのに理由がはっきりしないときに使います。手伝ってくれる人のためにファイルとして保存できます。ファイルにアプリの名前は入らず、何も送信されません。
- **サービスを開始、停止できます。** すべてのユーザーに対して起動するアプリの切り替えもできます。どちらも、セットアップで全員用にインストールした場合の機能です。オプションの Tasklumen サービスを通じて行い、Windows での承認は 1 回で、Tasklumen を終了するまで有効です。
- **Ctrl+Shift+Esc で開けます。** 全員用にインストールした場合は、[設定] の「タスク マネージャー」で、Windows がタスク マネージャーの代わりに Tasklumen を開くようにできます。Ctrl+Alt+Esc なら、Windows の変更は必要ありません。
- **9 つの言語に対応しています。** 英語、ヘブライ語、ドイツ語、スペイン語、フランス語、ポルトガル語、ロシア語、中国語、日本語から、Windows の表示言語に合わせて表示します。ヘブライ語では、ウィンドウが右から左への配置になります。

</details>

## インストール

Tasklumen は、Windows 11 と Windows 10 22H2 の、x64 と ARM64 用に作られています。自動テストは Windows 11 と Windows Server 2025 で実行しています。Windows 10 ではまだ誰もテストしていません。Windows 10 で試した方は、結果を[お知らせください](https://github.com/solvaris-studio/tasklumen/issues)。

**スマート アプリ コントロールがオンの場合、Tasklumen はおそらく起動しません。** プログラムにまだコード署名がないためです。Windows 11 では、1 つのプログラムだけを例外にすることはできません。署名付きのバージョンをお待ちください。Tasklumen のために保護をオフにしないでください。そのほかの PC では、[最初の起動](docs/INSTALL.md#the-first-start)のときに Windows が警告します。

セットアップかポータブル ZIP を、[最新のリリース](https://github.com/solvaris-studio/tasklumen/releases/latest)からダウンロードしてください。セットアップは、Tasklumen をすべてのユーザー用か、管理者なしで自分専用にインストールします。同意すると、Tasklumen は 1 日に 1 回新しいバージョンを確認します。インストールするのは、「インストール」を押したときだけです。[インストール、確認、削除](docs/INSTALL.md)のページで、[ダウンロードしたファイルの確認方法](docs/INSTALL.md#check-a-download)と [Tasklumen の削除方法](docs/INSTALL.md#remove-it)を説明しています。[コード署名ポリシー](CODE_SIGNING.md)もあります。

## ビルド

Windows 10 22H2 または Windows 11 (x64 または ARM64) と、次のものが必要です。

- [Rust](https://rustup.rs)。正しいバージョンが最初の使用時にインストールされます。`rust-toolchain.toml` をご覧ください。
- C++ のワークロードを含む Visual Studio Build Tools と、Windows SDK。ビルドでは、SDK の `fxc.exe` でシェーダーをコンパイルします。

```powershell
cargo run --profile quick -p tasklumen
```

## ドキュメント

リンク先の文書は英語です。

- [コマンド ライン](docs/COMMAND_LINE.md) (スクリプトでの使い方も含みます)
- [アーキテクチャ](docs/ARCHITECTURE.md): 各部分と、その間のルール
- [開発への参加](CONTRIBUTING.md)、[セキュリティ](SECURITY.md)、[プライバシー](PRIVACY.md)

コードの大部分は AI ツールを使って書かれています。何を取り込むかは 1 人の人間が決め、その責任を負います。どの変更も、自動テストに合格しなければ取り込まれません。

## ライセンス

[MIT](LICENSE-MIT) か [Apache-2.0](LICENSE-APACHE) の、お好きなほうを選べます。`vendor/` には、Longbridge と Zed Industries による GPUI Fast の 2 つのクレートに変更を加えたコピーがあります。ライセンスは Apache-2.0 で、一部の小さな部分は MIT です。詳しくは [vendor/README.md](vendor/README.md) をご覧ください。

Tasklumen は独立したプロジェクトで、Microsoft とは関係ありません。Microsoft および Windows は、Microsoft グループの企業の商標です。

<!-- solvaris-links:start -->

---

<p align="center">
  <b>制作: Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">ほかのアプリ、ゲーム、拡張機能</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  このプロジェクトは無料です。お役に立ったら、開発を支援できます:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
