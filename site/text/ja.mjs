// The words of the site in Japanese. The same names as in `en.mjs`; the build stops if one is missing.

export default {
  code: 'ja',
  lang: 'ja',
  dir: 'ltr',
  locale: 'ja_JP',
  path: '/ja/',
  name: '日本語',

  language: '言語',
  skip: '本文へ移動',
  menu: 'ページ',
  nav: { download: 'ダウンロード', news: '更新内容', help: 'ヘルプ', privacy: 'プライバシー' },

  home: {
    title: 'Tasklumen: PC が遅い理由を伝える、Windows 用タスク マネージャー',
    description:
      'Tasklumen を開くと、PC を遅くしているものがわかりやすい一文で表示されます。その根拠と、できることも示します。無料のオープンソースで、Windows 10 と 11 に対応しています。',
    heading: 'PC が遅い理由を伝える、Windows 用タスク マネージャー。',
    lead: '最初に表示されるのは結論です。PC を遅くしているものを伝えるわかりやすい一文と、その根拠、そしてできること。数値はクリック 1 つで見られます。Tasklumen は提案するだけで、決めるのはあなたです。',
    get: 'Tasklumen をダウンロード',
    getNote: '無料のオープンソース。Windows 10 22H2 と Windows 11 に対応。',

    stories: 'この PC を遅くしているのは?',
    story: { memory: 'メモリ', processor: 'プロセッサ', disk: 'ディスク', calm: 'なし' },
    storyAlt: {
      memory:
        '「現在」ページの表示: PC のメモリが不足しています: 空き 540 MB / 16.0 GB。Northwind Browser が最も多く使っています (8.5 GB)。その下に、理由、Northwind Browser に終了を依頼するボタン、アプリごとの使用量を比べる列があります。Northwind Browser の列が光っています。',
      processor:
        '「現在」ページの表示: プロセッサの使用率は 88% です。Lanternfish Video がそのうち 82% を使っています。その下に、理由、Lanternfish Video に終了を依頼するボタン、アプリごとの使用量を比べる列があります。Lanternfish Video の列が光っています。',
      disk: '「現在」ページの表示: ディスクが限界まで使われています。Saltmarsh Backup が最も多く読み書きしています (70 MB/s)。その下に、理由、使用量順にアプリを表示するボタン、アプリごとの使用量を比べる列があります。Saltmarsh Backup の列が光っています。',
      calm: '「現在」ページの表示: PC は正常に動作しています。測定できる範囲で、遅くしているものはありません。その下に、それでも遅いと感じるときのボタンと、直近 1 時間の 1 分ごとの記録があります。光っているものはありません。',
    },
    pictures: 'Tasklumen のデモ モードの実際の画面です。PC もアプリも架空のものです。',

    demoText:
      'デモでは、同じ画面を架空の PC のデータでブラウザーの中に表示します。クリックするまで読み込まれず、お使いの PC からは何も読み取りません。',
    demoButton: 'ブラウザーで試す',
    demoFrame: '架空の PC を表示する Tasklumen',
    demoLoading: 'デモを読み込んでいます…',
    demoReady: 'キーボードでデモから出るには、Esc を 2 回押してください。',
    demoFailed: 'このブラウザーではデモを実行できません。',

    does: 'できること',
    lookBack: '過去を振り返る',
    lookBackText:
      '10 分前や先週の火曜日に、PC を遅くしていたのは何だったのか。遅くなったときの記録を、そのとき Tasklumen が伝えたことと一緒に 1 件ずつ確認できます。30 日間の履歴は PC の中に残り、[設定] でオフにしたり削除したりできます。',
    lookBackAlt:
      '「振り返り」の表示: 直近 24 時間に PC が遅くなったのは 2 回です。グラフがその時刻を示し、一覧には 19:09 の「プロセッサが高負荷: Lanternfish Video」と 16:47 の「Windows の更新」が並んでいます。',
    processes: 'タスク マネージャーのページがすべて揃う',
    processesText:
      'プロセス、パフォーマンス、アプリの履歴、スタートアップ アプリ、ユーザー、詳細、サービス。読み取れない値は、ゼロではなく、読み取れないものとして表示します。',
    processesAlt:
      '「プロセス」ページの表示: 187 個のプロセスが 14.7 GB のメモリを使っています。その下の表はメモリの順に並び、アプリごとに棒が付いています。',
    more: [
      [
        'はっきりした原因がなければ、そう伝える',
        'メモリ不足、処理が追いつかないディスク、熱で遅くなるプロセッサ、バックグラウンドの更新。それぞれに専用のルールがあり、根拠も示します。どれにも当てはまらなければ、そのとおりに伝えます。',
      ],
      [
        'ファイルを開いたままのアプリを見つける',
        '「ファイルまたはポートを検索」で、ファイルやフォルダーを開いたままにしているプログラムや、ネットワークのポートを使っているプログラムの名前がわかります。',
      ],
      [
        '終了する前に確認する',
        '先に来るのは「終了を依頼」です。これなら、保存していない作業についてアプリが確認できます。「タスクを終了する」では、何が失われるかを表示します。',
      ],
    ],

    doesNot: 'しないこと',
    doesNotList: [
      '勝手に何かを終了したり変更したりしません。Tasklumen が提案し、あなたがクリックします。',
      'ドライバーをインストールしません。そのため、多くの PC ではプロセッサの温度が表示されません。',
      'アカウントも、広告も、利用状況の統計もありません。Tasklumen が見たものは [PC の中にとどまります](/privacy/)。',
      'Windows の掃除、調整、修復はしません。',
      '理由を AI モデルに尋ねません。文は決まったルールから作られ、その下に根拠が表示されます。',
    ],

    download: 'ダウンロード',
    version: 'バージョン {version} ({date} 公開)',
    firstStart: '初めて起動する前に',
    firstStartText: 'ファイルにはまだ署名がありません。Windows にとって未知のファイルなので、警告が表示されることがあります。',
    firstStartList: [
      'ブラウザーに、一般的にダウンロードされていないファイルだと表示されることがあります。',
      '「Windows によって PC が保護されました」と表示されることがあります。このサイトからダウンロードしたファイルで、続けたい場合は、「詳細情報」、「実行」の順に選んでください。',
      '**スマート アプリ コントロール (Smart App Control) がオンの場合、Tasklumen はおそらく起動しません。** Windows 11 では、1 つのプログラムだけを例外にすることはできません。署名付きのバージョンをお待ちください。Tasklumen のために保護をオフにしないでください。',
    ],
    signing: '詳しくは[コード署名ポリシー](/code-signing-policy/)をご覧ください。',
    files: 'ファイル',
    kindOfPc: 'ほとんどの PC は x64 です。お使いの PC の種類は、Windows の [設定] > [システム] > [バージョン情報] で確認できます。',
    setup: 'セットアップ',
    setupText: 'Tasklumen を PC の全員用か自分専用にインストールします。全員用には管理者の許可が必要で、自分専用には必要ありません。',
    portable: 'ポータブル版',
    portableText: '何もインストールしません。ZIP ファイルを展開して `tasklumen.exe` を起動します。',
    fileLabel: { setup: 'セットアップ ({arch})', portable: 'ポータブル ZIP ({arch})' },
    check: 'ダウンロードしたファイルを確認する',
    checkText:
      'お手元のファイルの SHA-256 を、ここにある値と比べてください。これでわかるのはファイルの出どころです。プログラムが無害であることの証明にはなりません。ソース コードは公開されています。',
    checkMore: 'どのファイルも、公開されているソースから GitHub がビルドし、その記録を残しています。GitHub のコマンド ラインで確認できます:',
    allReleases: '[GitHub にあるこのバージョン]({page}) (以前のバージョンもあります)',

    measured: '測定結果',
    measuredText:
      'Windows 11 x64 の PC 1 台で測定しました。バージョン {version} のリリース ビルドをポータブル版として使い、その間、ほかのプログラムがプロセッサの {othersLow} ～ {othersHigh} を使っていました。お使いの PC では違う数値になります。',
    measuredHead: ['項目', '結果', '測定方法'],
    measuredRows: [
      ['起動から実際のデータが画面に出るまで', '{start}', 'ウォーム スタート {startRuns} 回の中央値'],
      ['別のページへの切り替え', '{page}', '{pageRuns} 回の切り替えの中央値、最大 {pageMost}'],
      ['ウィンドウを開いているときのプロセッサ使用率', '{window}', '{windowMinutes} 分間、履歴を保存しながら測定'],
      ['通知領域のアイコンだけのときのプロセッサ使用率', '{tray}', '2 分間'],
    ],
    measuredOpen: 'メモリの使用量は、1 分後に {memoryFirst}、{memoryMinutes} 分後に {memoryLast}、最大で {memoryMost} でした。何日も動かし続けた場合については、まだ測定していません。',

    open: 'オープンソース',
    openText:
      'コードは GitHub にあり、MIT ライセンスか Apache 2.0 ライセンスのどちらかを選べます。コードの大部分は AI ツールを使って書かれています。どの変更も、自動テストに合格しなければ取り込まれません。',
    openLinks: [
      ['ソース コード', '{repo}'],
      ['ロードマップ', '{repo}/blob/main/ROADMAP.md'],
      ['問題を報告', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'Tasklumen の更新内容',
    description: 'PC が遅い理由を伝える Windows 用タスク マネージャー、Tasklumen の各バージョンの変更点です。',
    heading: ['最新バージョンは', '{version} です。'],
    lead: '公開日は {date} です。[ダウンロード](/#download)するか、下で各バージョンの変更点をご覧ください。',
    language: '変更点の本文は英語で書かれています。',
    next: '次のバージョンの変更点',
    nextText: '次の変更は完成していますが、ダウンロードできるバージョンにはまだ入っていません。',
    version: 'バージョン {version}',
  },

  help: {
    title: 'Tasklumen のヘルプ',
    description:
      'どのファイルをダウンロードするか、Windows の警告にどう対応するか、Tasklumen の更新と削除の方法、問題の報告先を説明します。',
    heading: ['うまく動かないときは、', 'ここから始めてください。'],
    lead: '知りたいことがここにない場合は、[GitHub で質問してください]({repo}/issues/new/choose)。Issue は公開されるので、ファイルや人の名前は書かないでください。',
  },

  privacy: {
    title: 'Tasklumen のプライバシー',
    description:
      'Tasklumen が見たものは PC の中にとどまります。アカウントも、広告も、利用状況の統計もありません。アプリが保存するもの、GitHub に問い合わせるとき、このサイトの動作を説明します。',
    heading: ['Tasklumen が見たものは', 'PC の中にとどまります。'],
    lead: 'アカウントも、広告も、利用状況の統計もありません。このページでは、アプリが何を保存するか、いつインターネットに接続するか、このサイトが何をするかを説明します。',
    app: 'アプリ',
    site: 'このサイト',
    outdated:
      '英語版は、この翻訳の後に変更されています。翻訳が更新されるまでは、[英語版]({repo}/blob/main/PRIVACY.md)の内容が優先されます。',
  },

  signing: {
    title: 'Tasklumen のコード署名ポリシー',
    description: 'Tasklumen のファイルには、まだコード署名証明書による署名がありません。それが何を意味するか、ダウンロードしたファイルをどう確認するかを説明します。',
    heading: ['Tasklumen のファイルには', 'まだ署名がありません。'],
    lead: 'そのため、初めて起動するときに Windows が警告することがあります。このページでは、それが何を意味するか、ダウンロードしたファイルをどう確認するかを説明します。',
  },

  missing: {
    title: 'ページが見つかりません',
    description: 'このアドレスに対応するページは見つかりませんでした。',
    heading: 'このアドレスにページはありません。',
    text: '移動した可能性があります。このサイトのページは次のとおりです:',
    home: 'ホーム',
  },

  footer: {
    signing: 'コード署名ポリシー',
    source: 'ソース コード',
    security: 'セキュリティの問題を報告',
    maker: '制作: Solvaris ([ほかのアプリ、ゲーム、拡張機能](https://solvaris-website.pages.dev/))',
    support:
      'Tasklumen は無料です。お役に立ったら、[Ko-fi](https://ko-fi.com/solvaris1)、[Buy Me a Coffee](https://buymeacoffee.com/solvaris)、[Patreon](https://www.patreon.com/c/Solvaris) で支援できます。',
    independent:
      'Tasklumen は独立したプロジェクトで、Microsoft とは関係ありません。Microsoft および Windows は、Microsoft グループの企業の商標です。',
  },
};
