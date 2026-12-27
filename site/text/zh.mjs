// The words of the site in Simplified Chinese. The same names as in `en.mjs`; the build stops if one is missing.

export default {
  code: 'zh',
  lang: 'zh-Hans',
  dir: 'ltr',
  locale: 'zh_CN',
  path: '/zh/',
  name: '简体中文',

  language: '语言',
  skip: '跳到正文',
  menu: '页面',
  nav: { download: '下载', news: '新变化', help: '帮助', privacy: '隐私' },

  home: {
    title: 'Tasklumen：告诉你电脑为什么慢的 Windows 任务管理器',
    description:
      '打开 Tasklumen，先看到一句简单明了的话：是什么拖慢了你的电脑。它会给出依据，并说明你可以怎么做。免费、开源，适用于 Windows 10 和 11。',
    heading: '这款 Windows 任务管理器会告诉你电脑为什么慢。',
    lead: '它一打开就给出结论：用一句简单的话说明是什么拖慢了电脑，依据是什么，你可以怎么做。想看数字，点一下就有。它提出建议，由你决定。',
    get: '下载 Tasklumen',
    getNote: '免费、开源，适用于 Windows 10 22H2 和 Windows 11。',

    stories: '是什么拖慢了这台电脑？',
    story: { memory: '内存', processor: '处理器', disk: '磁盘', calm: '运行正常' },
    storyAlt: {
      memory:
        '“现在”页面显示：你的电脑内存不足：可用 540 MB，共 16.0 GB。Northwind Browser 占用最多，8.5 GB。下方是原因、一个请求 Northwind Browser 关闭的按钮，以及比较各应用占用情况的柱形图。Northwind Browser 的柱形是亮的。',
      processor:
        '“现在”页面显示：处理器占用 88%。Lanternfish Video 用了其中 82%。下方是原因、一个请求 Lanternfish Video 关闭的按钮，以及比较各应用占用情况的柱形图。Lanternfish Video 的柱形是亮的。',
      disk: '“现在”页面显示：磁盘已满负荷。Saltmarsh Backup 读写最多，70 MB/s。下方是原因、一个按占用显示应用的按钮，以及比较各应用占用情况的柱形图。Saltmarsh Backup 的柱形是亮的。',
      calm: '“现在”页面显示：你的电脑运行正常。我们能测量到的一切都没有拖慢它。下方是一个在仍然觉得慢时使用的按钮，以及最近一小时逐分钟的情况。没有任何柱形是亮的。',
    },
    pictures: '这些是 Tasklumen 演示模式的真实截图：电脑和应用都是虚构的。',

    demoText: '演示就是同一个界面，在你的浏览器中运行，电脑是虚构的。只有在你点击之后才会加载，也不会读取你电脑上的任何内容。',
    demoButton: '在浏览器中试用',
    demoFrame: '显示虚构电脑的 Tasklumen',
    demoLoading: '正在加载演示…',
    demoReady: '要用键盘离开演示，请按两次 Esc。',
    demoFailed: '这个浏览器无法运行演示。',

    does: '它能做什么',
    lookBack: '回顾之前的情况',
    lookBackText:
      '十分钟前，或者上周二，是什么让电脑变慢的？你可以看到电脑每一次被拖慢的情况，以及 Tasklumen 当时说的话。30 天的历史记录只留在你的电脑上，可以在“设置”中关闭或删除。',
    lookBackAlt:
      '“回顾”页面显示：最近 24 小时有东西拖慢了你的电脑 2 次。图表显示发生的时间，列表中有 19:09 的处理器（因为 Lanternfish Video）和 16:47 的 Windows 更新。',
    processes: '任务管理器有的页面，它都有',
    processesText: '进程、性能、应用历史记录、启动应用、用户、详细信息和服务。读取不到的值会显示为缺失，绝不会显示为零。',
    processesAlt: '“进程”页面显示：187 个进程使用了 14.7 GB 内存。下方的表格按内存排序，每个应用都有一个条形。',
    more: [
      [
        '没有明显原因时，它会直说',
        '内存满了，磁盘跟不上，处理器因过热而降速，后台正在更新：每种情况都有自己的规则和依据。如果都不符合，那句话就会如实说明。',
      ],
      ['找出是谁占用了文件', '“查找文件或端口”会告诉你，是哪个程序打开着某个文件或文件夹，或者在使用某个网络端口。'],
      ['结束任何程序之前都会先问你', '首选是“请求关闭”，这样应用可以提醒你保存工作。“结束任务”会说明将丢失什么。'],
    ],

    doesNot: '它不做什么',
    doesNotList: [
      '它不会自行结束或更改任何东西。它提出建议，由你来点击。',
      '它不安装驱动程序。因此在很多电脑上看不到处理器温度。',
      '没有帐户，没有广告，没有使用情况统计。它看到的内容都[留在你的电脑上](/privacy/)。',
      '它不清理、不优化，也不修复 Windows。',
      '它不会向 AI 模型询问原因。那句话来自固定的规则，依据就在下方。',
    ],

    download: '下载',
    version: '版本 {version}，发布于 {date}。',
    firstStart: '第一次启动之前',
    firstStartText: '这些文件尚未签名。Windows 不认识它们，所以可能会向你发出警告。',
    firstStartList: [
      '浏览器可能会提示这个文件不常被下载。',
      'Windows 可能会显示“Windows 已保护你的电脑”。如果文件是从这里下载的，而且你想继续，请选择*更多信息*，然后选择*仍要运行*。',
      '**如果“智能应用控制”（Smart App Control）已打开，Tasklumen 很可能无法启动。**Windows 11 不能为单个程序设置例外。请等待签名的版本。不要为了我们关闭这项保护。',
    ],
    signing: '详情请看[代码签名政策](/code-signing-policy/)。',
    files: '文件',
    kindOfPc: '大多数电脑是 x64。在“设置”>“系统”>“系统信息”（Windows 10 中为“关于”）中可以看到你的电脑是哪一种。',
    setup: '安装程序',
    setupText: '可以为这台电脑上的所有人安装 Tasklumen，这需要管理员批准；也可以仅为你自己安装，不需要管理员。',
    portable: '便携版',
    portableText: '不安装任何东西。解压 ZIP 文件，然后启动 `tasklumen.exe`。',
    fileLabel: { setup: '{arch} 安装程序', portable: '{arch} 便携版 ZIP' },
    check: '检查下载的文件',
    checkText:
      '将你的文件的 SHA-256 与这里的值进行比较。这能说明文件来自哪里，但不能证明一个程序是无害的。源代码是公开的。',
    checkMore: '每个文件都由 GitHub 用公开的源代码构建，并留有记录。使用 GitHub 命令行工具：',
    allReleases: '[GitHub 上的这个版本]({page})，那里也有更早的版本',

    measured: '我们测量的结果',
    measuredText:
      '在一台 Windows 11 x64 电脑上测量：版本 {version} 的正式构建，便携版，测量时其他程序占用了 {othersLow} 到 {othersHigh} 的处理器。在你的电脑上，数字会有所不同。',
    measuredHead: ['项目', '结果', '测量方式'],
    measuredRows: [
      ['从启动到屏幕上出现真实数据', '{start}', '{startRuns} 次热启动的中位数'],
      ['切换到另一个页面', '{page}', '{pageRuns} 次切换的中位数，最长 {pageMost}'],
      ['窗口打开时的处理器占用', '{window}', '{windowMinutes} 分钟，期间保存历史记录'],
      ['只在通知区域显示图标时的处理器占用', '{tray}', '2 分钟'],
    ],
    measuredOpen:
      '内存占用在第一分钟后为 {memoryFirst}，{memoryMinutes} 分钟后为 {memoryLast}，最高 {memoryMost}。连续运行几天会怎样，目前还没有测量。',

    open: '开源',
    openText:
      '代码在 GitHub 上，采用 MIT 或 Apache 2.0 许可证，由你选择。大部分代码是用 AI 工具编写的。每项更改都必须通过自动测试才能合并。',
    openLinks: [
      ['源代码', '{repo}'],
      ['路线图', '{repo}/blob/main/ROADMAP.md'],
      ['报告问题', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'Tasklumen 的新变化',
    description: 'Tasklumen 每个版本的更改。Tasklumen 是一款 Windows 任务管理器，会告诉你电脑为什么慢。',
    heading: ['最新版本是 ', '{version}。'],
    lead: '它发布于 {date}。你可以[下载它](/#download)，或者看看每个版本更改了什么。',
    language: '更改内容本身是用英文写的。',
    next: '下一个版本会带来什么',
    nextText: '这些更改已经完成，但可供下载的版本中还没有。',
    version: '版本 {version}',
  },

  help: {
    title: 'Tasklumen 帮助',
    description: '该下载哪个文件，遇到 Windows 的警告怎么办，怎样更新和卸载 Tasklumen，以及在哪里报告问题。',
    heading: ['遇到问题了？', '从这里开始。'],
    lead: '如果这里没有你的问题，请[在 GitHub 上提问]({repo}/issues/new/choose)。那里的内容是公开的，所以请不要写出文件名和人名。',
  },

  privacy: {
    title: 'Tasklumen 的隐私',
    description:
      'Tasklumen 看到的内容都留在你的电脑上：没有帐户，没有广告，没有使用情况统计。这里说明应用保存什么，何时询问 GitHub，以及本网站做什么。',
    heading: ['Tasklumen 看到的内容', '都留在你的电脑上。'],
    lead: '没有帐户，没有广告，没有使用情况统计。本页说明应用保存什么，何时联网，以及本网站做什么。',
    app: '应用',
    site: '本网站',
    outdated: '这份译文完成之后，英文版又有更改。在译文更新之前，以[英文版]({repo}/blob/main/PRIVACY.md)为准。',
  },

  signing: {
    title: 'Tasklumen 的代码签名政策',
    description: 'Tasklumen 的文件尚未使用代码签名证书签名。这里说明这意味着什么，以及怎样检查下载的文件。',
    heading: ['Tasklumen 的文件', '尚未签名。'],
    lead: '因此，第一次启动时 Windows 可能会向你发出警告。本页说明这意味着什么，以及怎样检查下载的文件。',
  },

  missing: {
    title: '找不到页面',
    description: '这个地址没有对应的页面。你可以从这里前往本网站的其他页面。',
    heading: '这个地址没有页面。',
    text: '它可能已经移到别处。本网站有以下页面：',
    home: '首页',
  },

  footer: {
    signing: '代码签名政策',
    source: '源代码',
    security: '报告安全问题',
    maker: '由 Solvaris 制作：[更多应用、游戏和扩展](https://solvaris-website.pages.dev/)',
    support:
      'Tasklumen 是免费的。如果它对你有帮助，你可以在 [Ko-fi](https://ko-fi.com/solvaris1)、[Buy Me a Coffee](https://buymeacoffee.com/solvaris) 或 [Patreon](https://www.patreon.com/c/Solvaris) 上支持它。',
    independent: 'Tasklumen 是独立项目，与 Microsoft 没有关联。Microsoft 和 Windows 是 Microsoft 集团公司的商标。',
  },
};
