// The words of the site in English. The other languages have the same names; the build stops if one is missing.
// Values may use the Markdown of `lib/markdown.mjs`. A link that begins with / leads to the page in
// the language of the text.

export default {
  code: 'en',
  lang: 'en',
  dir: 'ltr',
  locale: 'en_US',
  path: '/',
  name: 'English',

  language: 'Language',
  skip: 'Skip to the content',
  menu: 'Pages',
  nav: { download: 'Download', news: 'What is new', help: 'Help', privacy: 'Privacy' },

  home: {
    title: 'Tasklumen: a task manager for Windows that tells you why your PC is slow',
    description:
      'Tasklumen opens with one plain sentence about what is slowing your PC down, shows the evidence and says what you can do. Free and open source, for Windows 10 and 11.',
    heading: 'A task manager for Windows that tells you why your PC is slow.',
    lead: 'It opens with a conclusion: one plain sentence about what is slowing the PC down, the evidence for it, and what you can do. The numbers are one click away. It suggests and you decide.',
    get: 'Download Tasklumen',
    getNote: 'Free and open source, for Windows 10 22H2 and Windows 11.',

    stories: 'What is slowing this PC down?',
    story: { memory: 'Memory', processor: 'Processor', disk: 'Disk', calm: 'Nothing' },
    storyAlt: {
      memory:
        'The page Now says: Your PC is low on memory, 540 MB of 16.0 GB is free. Northwind Browser is using the most, 8.5 GB. Under it stand the reason, a button that asks Northwind Browser to close, and columns that compare what the apps use. The column of Northwind Browser is lit.',
      processor:
        'The page Now says: The processor is 88% busy. Lanternfish Video is using 82%. Under it stand the reason, a button that asks Lanternfish Video to close, and columns that compare what the apps use. The column of Lanternfish Video is lit.',
      disk: 'The page Now says: The disk is fully busy. Saltmarsh Backup is reading and writing the most, 70 MB/s. Under it stand the reason, a button that shows the apps by use, and columns that compare what the apps use. The column of Saltmarsh Backup is lit.',
      calm: 'The page Now says: Your PC is running normally. Nothing we can measure is slowing it down. Under it stand a button for when it still feels slow, and the last hour, minute by minute. Nothing is lit.',
    },
    pictures: 'Real pictures of Tasklumen in its demo mode: a made-up PC with made-up apps.',

    demoText:
      'The demo is the same interface in your browser, with a made-up PC. It loads only after your click, and it reads nothing from your PC.',
    demoButton: 'Try it in the browser',
    demoFrame: 'Tasklumen with a made-up PC',
    demoLoading: 'The demo is loading…',
    demoReady: 'To leave the demo with the keyboard, press Esc twice.',
    demoFailed: 'This browser cannot run the demo.',

    does: 'What it does',
    lookBack: 'It looks back',
    lookBackText:
      'What made the PC slow ten minutes ago, or last Tuesday? You see each time something slowed it down, with what Tasklumen said then. The history of 30 days stays on your PC, and Settings turns it off or deletes it.',
    lookBackAlt:
      'Look back says: Something slowed your PC down 2 times in the last 24 hours. A chart shows when, and a list names the processor at 19:09, because of Lanternfish Video, and Windows updates at 16:47.',
    processes: 'It has every page of Task Manager',
    processesText:
      'Processes, performance, app history, startup apps, users, details and services. A value it cannot read is shown as missing, never as zero.',
    processesAlt:
      'The page Processes says: 187 processes are using 14.7 GB of memory. The table below it is sorted by memory, with a bar for each app.',
    more: [
      [
        'It says when there is no clear cause',
        'Full memory, a disk that cannot keep up, a processor that slows down because of heat, an update in the background: each has its own rule, with evidence. If nothing fits, the sentence says so.',
      ],
      [
        'It finds what keeps a file open',
        '“Find a file or port” names the program that keeps a file or a folder open, or that uses a network port.',
      ],
      [
        'It asks before it ends anything',
        '“Ask to close” comes first, so that an app can ask about unsaved work. “End task” says what will be lost.',
      ],
    ],

    doesNot: 'What it does not do',
    doesNotList: [
      'It ends and changes nothing on its own. It suggests, and you click.',
      'It installs no driver. That is why the processor temperature is missing on many PCs.',
      'It has no account, no ads and no usage statistics. What it sees [stays on your PC](/privacy/).',
      'It does not clean, tune or repair Windows.',
      'It does not ask an AI model for the reason. The sentence comes from fixed rules, and the evidence stands under it.',
    ],

    download: 'Download',
    version: 'Version {version}, released on {date}.',
    firstStart: 'Before the first start',
    firstStartText: 'The files are not signed yet. Windows does not know them, so it may warn you.',
    firstStartList: [
      'Your browser may say that the file is not commonly downloaded.',
      'Windows may show “Windows protected your PC”. If you downloaded the file from here and want to go on, choose *More info*, then *Run anyway*.',
      '**If Smart App Control is on, Tasklumen will probably not start.** Windows 11 has no exception for a single program. Please wait for a signed version. Do not turn the protection off for us.',
    ],
    signing: 'The details are in the [Code signing policy](/code-signing-policy/).',
    files: 'Files',
    kindOfPc: 'Most PCs are x64. Settings > System > About says which kind yours is.',
    setup: 'Setup',
    setupText: 'Installs Tasklumen for everybody on the PC, which asks for an administrator, or only for you, which does not.',
    portable: 'Portable',
    portableText: 'Installs nothing. Unpack the ZIP file and start `tasklumen.exe`.',
    fileLabel: { setup: 'Setup for {arch}', portable: 'Portable ZIP for {arch}' },
    check: 'Check the file you downloaded',
    checkText:
      'Compare the SHA-256 of your file with the one here. This shows where the file comes from. It does not prove that a program is harmless. The source code is public.',
    checkMore: 'GitHub built every file from the public source and keeps a record of it. With the GitHub command line:',
    allReleases: '[This version on GitHub]({page}), with the older ones',

    measured: 'What we measured',
    measuredText:
      'Measured on one PC with Windows 11 x64: a release build of version {version}, as a portable copy, while other programs used {othersLow} to {othersHigh} of the processor. Your PC will give other numbers.',
    measuredHead: ['What', 'Result', 'How it was measured'],
    measuredRows: [
      ['From the start to real data on the screen', '{start}', 'Median of {startRuns} warm starts'],
      ['Change to another page', '{page}', 'Median of {pageRuns} changes, at most {pageMost}'],
      ['Processor use with the window open', '{window}', '{windowMinutes} minutes, while it kept its history'],
      ['Processor use as an icon in the tray', '{tray}', '2 minutes'],
    ],
    measuredOpen: 'Memory was {memoryFirst} after the first minute and {memoryLast} after {memoryMinutes} minutes, {memoryMost} at most. What happens over days is not measured yet.',

    open: 'Open source',
    openText:
      'The code is on GitHub under the MIT or the Apache 2.0 license, as you choose. Most of it is written with AI tools. Every change has to pass automated tests before it is merged.',
    openLinks: [
      ['Source code', '{repo}'],
      ['Roadmap', '{repo}/blob/main/ROADMAP.md'],
      ['Report a problem', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'What is new in Tasklumen',
    description: 'The changes in every version of Tasklumen, the task manager for Windows that says why your PC is slow.',
    heading: ['The newest version is', '{version}.'],
    lead: 'It was released on {date}. [Download it](/#download), or read what changed in each version.',
    language: '',
    next: 'What the next version brings',
    nextText: 'These changes are finished, but no version for download has them yet.',
    version: 'Version {version}',
  },

  help: {
    title: 'Help for Tasklumen',
    description:
      'Which file to download, what to do about a warning from Windows, how to update and remove Tasklumen, and where to report a problem.',
    heading: ['Something does not work?', 'Start here.'],
    lead: 'If your question is not here, [ask it on GitHub]({repo}/issues/new/choose). Issues are public, so leave out names of files and people.',
  },

  privacy: {
    title: 'Privacy of Tasklumen',
    description:
      'What Tasklumen sees stays on your PC: no account, no ads, no usage statistics. What the app stores, when it asks GitHub, and what this website does.',
    heading: ['What Tasklumen sees', 'stays on your PC.'],
    lead: 'No account, no ads, no usage statistics. This page says what the app stores, when it goes online, and what this website does.',
    app: 'The app',
    site: 'This website',
    outdated: '',
  },

  signing: {
    title: 'Code signing policy of Tasklumen',
    description: 'The files of Tasklumen are not signed with a code signing certificate yet. What that means, and how to check a download.',
    heading: ['The files of Tasklumen are', 'not signed yet.'],
    lead: 'So Windows may warn you at the first start. This page says what that means and how to check a download.',
  },

  missing: {
    title: 'Page not found',
    description: 'This address leads to no page.',
    heading: 'There is no page at this address.',
    text: 'It may have moved. These are the pages of the site:',
    home: 'Home',
  },

  footer: {
    signing: 'Code signing policy',
    source: 'Source code',
    security: 'Report a security problem',
    maker: 'Made by Solvaris: [more apps, games and extensions](https://solvaris-website.pages.dev/)',
    support:
      'Tasklumen is free. If it helps you, you can support it on [Ko-fi](https://ko-fi.com/solvaris1), [Buy Me a Coffee](https://buymeacoffee.com/solvaris) or [Patreon](https://www.patreon.com/c/Solvaris).',
    independent:
      'Tasklumen is an independent project and is not affiliated with Microsoft. Microsoft and Windows are trademarks of the Microsoft group of companies.',
  },
};
