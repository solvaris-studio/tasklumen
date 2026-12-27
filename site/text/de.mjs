// The words of the site in German. The same names as in `en.mjs`; the build stops if one is missing.

export default {
  code: 'de',
  lang: 'de',
  dir: 'ltr',
  locale: 'de_DE',
  path: '/de/',
  name: 'Deutsch',

  language: 'Sprache',
  skip: 'Zum Inhalt springen',
  menu: 'Seiten',
  nav: { download: 'Download', news: 'Neuigkeiten', help: 'Hilfe', privacy: 'Datenschutz' },

  home: {
    title: 'Tasklumen: ein Task-Manager für Windows, der Ihnen sagt, warum Ihr PC langsam ist',
    description:
      'Tasklumen sagt zuerst in einem einfachen Satz, was Ihren PC bremst, zeigt die Belege und was Sie tun können. Kostenlos und Open Source, für Windows 10 und 11.',
    heading: 'Ein Task-Manager für Windows, der Ihnen sagt, warum Ihr PC langsam ist.',
    lead: 'Er beginnt mit dem Ergebnis: ein einfacher Satz darüber, was den PC bremst, die Belege dafür und was Sie tun können. Die Zahlen sind einen Klick entfernt. Er schlägt vor, und Sie entscheiden.',
    get: 'Tasklumen herunterladen',
    getNote: 'Kostenlos und Open Source, für Windows 10 22H2 und Windows 11.',

    stories: 'Was bremst diesen PC?',
    story: { memory: 'Arbeitsspeicher', processor: 'Prozessor', disk: 'Datenträger', calm: 'Nichts' },
    storyAlt: {
      memory:
        'Die Seite „Jetzt“ sagt: Der Arbeitsspeicher wird knapp: 540 MB von 16,0 GB frei. Northwind Browser nutzt am meisten, 8,5 GB. Darunter stehen der Grund, eine Schaltfläche, die Northwind Browser zum Schließen auffordert, und Säulen, die vergleichen, was die Apps nutzen. Die Säule von Northwind Browser leuchtet.',
      processor:
        'Die Seite „Jetzt“ sagt: Der Prozessor ist zu 88 % ausgelastet. Lanternfish Video nutzt 82 %. Darunter stehen der Grund, eine Schaltfläche, die Lanternfish Video zum Schließen auffordert, und Säulen, die vergleichen, was die Apps nutzen. Die Säule von Lanternfish Video leuchtet.',
      disk: 'Die Seite „Jetzt“ sagt: Der Datenträger ist voll ausgelastet. Saltmarsh Backup liest und schreibt am meisten, 70 MB/s. Darunter stehen der Grund, eine Schaltfläche, die die Apps nach Nutzung zeigt, und Säulen, die vergleichen, was die Apps nutzen. Die Säule von Saltmarsh Backup leuchtet.',
      calm: 'Die Seite „Jetzt“ sagt: Ihr PC läuft normal. Nichts, was wir messen können, bremst ihn. Darunter stehen eine Schaltfläche für den Fall, dass er sich noch langsam anfühlt, und die letzte Stunde, Minute für Minute. Nichts leuchtet.',
    },
    pictures: 'Echte Bilder von Tasklumen im Demomodus: ein erfundener PC mit erfundenen Apps.',

    demoText:
      'Die Demo ist dieselbe Oberfläche in Ihrem Browser, mit einem erfundenen PC. Sie wird erst nach Ihrem Klick geladen und liest nichts von Ihrem PC.',
    demoButton: 'Im Browser ausprobieren',
    demoFrame: 'Tasklumen mit einem erfundenen PC',
    demoLoading: 'Die Demo wird geladen…',
    demoReady: 'Um die Demo mit der Tastatur zu verlassen, drücken Sie zweimal Esc.',
    demoFailed: 'Dieser Browser kann die Demo nicht ausführen.',

    does: 'Was Tasklumen tut',
    lookBack: 'Es blickt zurück',
    lookBackText:
      'Was hat den PC vor zehn Minuten gebremst, oder am letzten Dienstag? Sie sehen jedes Mal, wenn ihn etwas gebremst hat, und was Tasklumen dazu gesagt hat. Der Verlauf von 30 Tagen bleibt auf Ihrem PC, und in den Einstellungen lässt er sich ausschalten oder löschen.',
    lookBackAlt:
      'Der Rückblick sagt: In den letzten 24 Stunden hat etwas Ihren PC 2-mal gebremst. Ein Diagramm zeigt, wann, und eine Liste nennt den Prozessor um 19:09, wegen Lanternfish Video, und Windows-Updates um 16:47.',
    processes: 'Es hat jede Seite des Task-Managers',
    processesText:
      'Prozesse, Leistung, App-Verlauf, Autostart-Apps, Benutzer, Details und Dienste. Ein Wert, den es nicht lesen kann, wird als fehlend gezeigt, nie als null.',
    processesAlt:
      'Die Seite „Prozesse“ sagt: 187 Prozesse nutzen 14,7 GB Arbeitsspeicher. Die Tabelle darunter ist nach Arbeitsspeicher sortiert, mit einem Balken für jede App.',
    more: [
      [
        'Es sagt auch, wenn kein Grund klar ist',
        'Voller Arbeitsspeicher, ein Datenträger, der nicht nachkommt, ein Prozessor, den Hitze bremst, ein Update im Hintergrund: Für alles gibt es eine eigene Regel, mit Belegen. Passt nichts davon, sagt der Satz das.',
      ],
      [
        'Es findet, was eine Datei geöffnet hält',
        '„Datei oder Port suchen“ nennt das Programm, das eine Datei oder einen Ordner geöffnet hält oder einen Netzwerkport nutzt.',
      ],
      [
        'Es fragt, bevor es etwas beendet',
        '„Zum Schließen auffordern“ kommt zuerst, damit eine App nach nicht gespeicherter Arbeit fragen kann. „Task beenden“ sagt, was verloren geht.',
      ],
    ],

    doesNot: 'Was Tasklumen nicht tut',
    doesNotList: [
      'Es beendet und ändert nichts von sich aus. Es schlägt vor, und Sie klicken.',
      'Es installiert keinen Treiber. Deshalb fehlt auf vielen PCs die Temperatur des Prozessors.',
      'Es hat kein Konto, keine Werbung und keine Nutzungsstatistik. Was es sieht, [bleibt auf Ihrem PC](/privacy/).',
      'Es bereinigt, optimiert und repariert Windows nicht.',
      'Es fragt kein KI-Modell nach dem Grund. Der Satz entsteht aus festen Regeln, und die Belege stehen darunter.',
    ],

    download: 'Download',
    version: 'Version {version}, erschienen am {date}.',
    firstStart: 'Vor dem ersten Start',
    firstStartText: 'Die Dateien sind noch nicht signiert. Windows kennt sie nicht und warnt Sie daher vielleicht.',
    firstStartList: [
      'Ihr Browser sagt vielleicht, dass die Datei nicht häufig heruntergeladen wird.',
      'Windows zeigt vielleicht „Der Computer wurde durch Windows geschützt“. Wenn Sie die Datei von hier heruntergeladen haben und fortfahren möchten, wählen Sie *Weitere Informationen* und dann *Trotzdem ausführen*.',
      '**Wenn Smart App Control (die intelligente App-Steuerung) eingeschaltet ist, startet Tasklumen wahrscheinlich nicht.** Windows 11 kennt keine Ausnahme für ein einzelnes Programm. Bitte warten Sie auf eine signierte Version. Schalten Sie den Schutz nicht für uns aus.',
    ],
    signing: 'Näheres steht in der [Richtlinie zur Codesignatur](/code-signing-policy/).',
    files: 'Dateien',
    kindOfPc: 'Die meisten PCs sind x64. Was für einer Ihrer ist, steht unter Einstellungen > System > Info.',
    setup: 'Setup',
    setupText:
      'Installiert Tasklumen für alle Benutzer des PCs, wofür Windows nach einem Administrator fragt, oder nur für Sie, ohne Administrator.',
    portable: 'Portabel',
    portableText: 'Installiert nichts. Entpacken Sie die ZIP-Datei und starten Sie `tasklumen.exe`.',
    fileLabel: { setup: 'Setup für {arch}', portable: 'Portable ZIP-Datei für {arch}' },
    check: 'Die heruntergeladene Datei prüfen',
    checkText:
      'Vergleichen Sie den SHA-256-Wert Ihrer Datei mit dem, der hier steht. Das zeigt, woher die Datei kommt. Es beweist nicht, dass ein Programm harmlos ist. Der Quellcode ist öffentlich.',
    checkMore: 'GitHub hat jede Datei aus dem öffentlichen Quellcode gebaut und bewahrt einen Nachweis darüber auf. Mit der Befehlszeile von GitHub:',
    allReleases: '[Diese Version auf GitHub]({page}), zusammen mit den älteren',

    measured: 'Was wir gemessen haben',
    measuredText:
      'Gemessen auf einem PC mit Windows 11 x64: ein Release-Build von Version {version} als portable Kopie, während andere Programme {othersLow} bis {othersHigh} des Prozessors nutzten. Ihr PC wird andere Zahlen liefern.',
    measuredHead: ['Was', 'Ergebnis', 'Wie gemessen wurde'],
    measuredRows: [
      ['Vom Start bis zu echten Daten auf dem Bildschirm', '{start}', 'Median aus {startRuns} Warmstarts'],
      ['Wechsel auf eine andere Seite', '{page}', 'Median aus {pageRuns} Wechseln, höchstens {pageMost}'],
      ['Prozessornutzung mit offenem Fenster', '{window}', '{windowMinutes} Minuten, während der Verlauf aufgezeichnet wurde'],
      ['Prozessornutzung als Symbol im Infobereich', '{tray}', '2 Minuten'],
    ],
    measuredOpen:
      'Der Arbeitsspeicher lag nach der ersten Minute bei {memoryFirst} und nach {memoryMinutes} Minuten bei {memoryLast}, höchstens bei {memoryMost}. Was über mehrere Tage geschieht, ist noch nicht gemessen.',

    open: 'Open Source',
    openText:
      'Der Code steht auf GitHub, wahlweise unter der MIT- oder der Apache-2.0-Lizenz. Der größte Teil ist mit KI-Werkzeugen geschrieben. Jede Änderung muss automatische Tests bestehen, bevor sie übernommen wird.',
    openLinks: [
      ['Quellcode', '{repo}'],
      ['Roadmap', '{repo}/blob/main/ROADMAP.md'],
      ['Ein Problem melden', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'Neuigkeiten in Tasklumen',
    description: 'Die Änderungen in jeder Version von Tasklumen, dem Task-Manager für Windows, der sagt, warum Ihr PC langsam ist.',
    heading: ['Die neueste Version ist', '{version}.'],
    lead: 'Sie ist am {date} erschienen. [Laden Sie sie herunter](/#download), oder lesen Sie, was sich in jeder Version geändert hat.',
    language: 'Die Änderungen selbst sind auf Englisch beschrieben.',
    next: 'Was die nächste Version bringt',
    nextText: 'Diese Änderungen sind fertig, aber noch in keiner Version zum Herunterladen enthalten.',
    version: 'Version {version}',
  },

  help: {
    title: 'Hilfe zu Tasklumen',
    description:
      'Welche Datei Sie brauchen, was bei einer Warnung von Windows zu tun ist, wie Sie Tasklumen aktualisieren und entfernen und wo Sie ein Problem melden.',
    heading: ['Etwas funktioniert nicht?', 'Hier finden Sie Hilfe.'],
    lead: 'Wenn Ihre Frage hier fehlt, [stellen Sie sie auf GitHub]({repo}/issues/new/choose). Die Beiträge dort sind öffentlich, lassen Sie also Namen von Dateien und Personen weg.',
  },

  privacy: {
    title: 'Datenschutz bei Tasklumen',
    description:
      'Was Tasklumen sieht, bleibt auf Ihrem PC: kein Konto, keine Werbung, keine Nutzungsstatistik. Was die App speichert, wann sie GitHub fragt und was diese Website tut.',
    heading: ['Was Tasklumen sieht,', 'bleibt auf Ihrem PC.'],
    lead: 'Kein Konto, keine Werbung, keine Nutzungsstatistik. Hier steht, was die App speichert, wann sie ins Internet geht und was diese Website tut.',
    app: 'Die App',
    site: 'Diese Website',
    outdated:
      'Der englische Text ist neuer als diese Übersetzung. Bis sie angepasst ist, gilt der [englische Text]({repo}/blob/main/PRIVACY.md).',
  },

  signing: {
    title: 'Richtlinie zur Codesignatur von Tasklumen',
    description:
      'Die Dateien von Tasklumen sind noch nicht mit einem Zertifikat für Codesignatur signiert. Was das bedeutet und wie Sie einen Download prüfen.',
    heading: ['Die Dateien von Tasklumen sind', 'noch nicht signiert.'],
    lead: 'Deshalb warnt Windows Sie vielleicht beim ersten Start. Hier steht, was das bedeutet und wie Sie einen Download prüfen.',
  },

  missing: {
    title: 'Seite nicht gefunden',
    description: 'Diese Adresse führt zu keiner Seite.',
    heading: 'Unter dieser Adresse gibt es keine Seite.',
    text: 'Vielleicht ist sie umgezogen. Das sind die Seiten der Website:',
    home: 'Startseite',
  },

  footer: {
    signing: 'Richtlinie zur Codesignatur',
    source: 'Quellcode',
    security: 'Ein Sicherheitsproblem melden',
    maker: 'Von Solvaris: [weitere Apps, Spiele und Erweiterungen](https://solvaris-website.pages.dev/)',
    support:
      'Tasklumen ist kostenlos. Wenn es Ihnen hilft, können Sie es auf [Ko-fi](https://ko-fi.com/solvaris1), [Buy Me a Coffee](https://buymeacoffee.com/solvaris) oder [Patreon](https://www.patreon.com/c/Solvaris) unterstützen.',
    independent:
      'Tasklumen ist ein unabhängiges Projekt und steht in keiner Verbindung zu Microsoft. Microsoft und Windows sind Marken der Microsoft-Unternehmensgruppe.',
  },
};
