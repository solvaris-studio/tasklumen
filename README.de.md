<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Logo von Tasklumen"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>Ein Task-Manager für Windows, der Ihnen sagt, warum Ihr PC langsam ist.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Download für Windows"></a>
  <a href="https://tasklumen.pages.dev/de/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Website: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="Neueste Version"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11 und Windows 10, das noch nicht getestet ist">
  <a href="#lizenz"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="MIT- oder Apache-2.0-Lizenz"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/de/now.webp" width="800" alt="Die erste Seite: Der Prozessor ist stark ausgelastet, und Lanternfish Video nutzt am meisten davon. Darunter steht eine Schaltfläche, die die App zum Schließen auffordert"></p>

Tasklumen beginnt mit dem Ergebnis: ein einfacher Satz darüber, was den PC bremst, die Belege dafür und was Sie tun können. Die Zahlen sind einen Klick entfernt. Es schlägt vor, und Sie entscheiden: Von sich aus beendet oder ändert es nie etwas.

> **Noch nicht signiert.** Die Programme haben noch keine Codesignatur: Wenn in Ihrem Windows 11 Smart App Control (die intelligente App-Steuerung) eingeschaltet ist, startet Tasklumen wahrscheinlich [nicht](docs/INSTALL.md#the-first-start).

## Was es tut

- **Sagt, was los ist.** Voller Arbeitsspeicher, ein Datenträger, der nicht nachkommt, ein Prozessor, den Hitze bremst, ein Update im Hintergrund. Wenn kein Grund klar ist, sagt es auch das.
- **Blickt zurück.** Was hat den PC vor zehn Minuten gebremst, oder am letzten Dienstag? Es zeigt jedes Mal, wenn ihn etwas gebremst hat, und was Tasklumen dazu gesagt hat.
- **Hat jede Seite des Task-Managers:** Prozesse, Leistung, App-Verlauf, Autostart-Apps, Benutzer, Details und Dienste.
- **Findet das Programm,** das eine Datei oder einen Ordner geöffnet hält oder einen Netzwerkport nutzt.
- **Fragt, bevor es etwas beendet.** „Zum Schließen auffordern“ kommt zuerst; „Task beenden“ sagt, was verloren geht.
- **Bleibt auf Ihrem PC.** Der Verlauf von 30 Tagen gehört Ihnen: In den Einstellungen lässt er sich ausschalten oder löschen. Ein Wert, den es nicht lesen kann, wird als fehlend gezeigt, nie als null, und es installiert keinen Treiber.

<p align="center">
  <img src="docs/images/de/processes.webp" width="32%" alt="Prozesse, mit dem Arbeitsspeicher jeder App als Balken">
  <img src="docs/images/de/performance.webp" width="32%" alt="Leistung in der letzten Minute">
  <img src="docs/images/de/history.webp" width="32%" alt="Was jede App in den letzten sieben Tagen genutzt hat">
</p>
<p align="center"><sub>Die Bilder zeigen den Demomodus: einen erfundenen PC mit erfundenen Apps.<br><a href="https://tasklumen.pages.dev/de/#demo">Im Browser ausprobieren</a></sub></p>

<details>
<summary><b>Was es sonst noch kann</b></summary>

- **Strg+K** findet eine App, eine Seite, einen Dienst oder einen Befehl nach einem Teil des Namens. Auch alles andere im Fenster lässt sich mit der Tastatur bedienen: Tab, Pfeiltasten und Eingabe.
- **Steht still, wenn Sie lesen möchten.** In den Einstellungen legen Sie fest, wie oft sich die Zahlen ändern, oder halten sie an. F5 misst sofort.
- **Bleibt im Infobereich**, wenn Sie das möchten: Das Symbol zeigt, wie ausgelastet der Prozessor ist, und leuchtet auf, wenn etwas den PC bremst. Ein Klick zeigt, was es ist, ohne das ganze Fenster. Strg+Alt+Esc öffnet das Fenster. Tasklumen kann auch mit Windows starten.
- **Ein Widget** zeigt dasselbe über Ihren anderen Fenstern, wenn Sie es einschalten: klein, mittel oder groß, und dort, wohin Sie es ziehen.
- **Antwortet auch im Terminal:** `tl why` gibt denselben Satz aus, `tl history`, was den PC früher gebremst hat, `tl ps`, was gerade am meisten nutzt, und `--json` liefert alles auch für ein Skript. `tl doctor` sagt für einen Problembericht, was auf diesem PC gelesen werden kann, und `tl record` zeichnet zwei Minuten ohne die Namen Ihrer Apps auf. Näheres steht unter [Befehlszeile](docs/COMMAND_LINE.md).
- **Antwortet Ihrem KI-Assistenten**, wenn Sie es erlauben: `tl mcp` verbindet einen, der das Model Context Protocol spricht, damit Sie ihn fragen können, warum der PC langsam ist. Es liest nur und ist aus, bis Sie es einschalten.
- **Zeichnet eine Minute auf**, während sich der PC langsam anfühlt, wenn der Grund nicht klar ist. Sie speichern die Aufnahme als Datei für jemanden, der Ihnen hilft. Die Namen Ihrer Apps stehen nicht darin, und nichts wird gesendet.
- **Startet und beendet Dienste** und schaltet Apps um, die für alle Benutzer starten, in der Kopie, die Setup für alle Benutzer installiert hat. Das läuft über den optionalen Tasklumen-Dienst, nach einer einzigen Zustimmung in Windows, die gilt, bis Tasklumen beendet wird.
- **Öffnet sich mit Strg+Umschalt+Esc**, wenn Sie möchten: In der Kopie für alle Benutzer lässt sich unter Einstellungen > Task-Manager festlegen, dass Windows Tasklumen anstelle des Task-Managers öffnet. Strg+Alt+Esc braucht keine Änderung an Windows.
- **Spricht Englisch, Hebräisch, Deutsch, Spanisch, Französisch, Portugiesisch, Russisch, Chinesisch und Japanisch**, je nach der Anzeigesprache von Windows. Auf Hebräisch laufen die Fenster von rechts nach links.

</details>

## Installieren

Tasklumen ist für Windows 11 und für Windows 10 22H2 gemacht, x64 und ARM64. Die automatischen Tests laufen unter Windows 11 und Windows Server 2025. Unter Windows 10 hat es noch niemand getestet. Wenn Sie es dort ausprobieren, [schreiben Sie uns](https://github.com/solvaris-studio/tasklumen/issues) bitte, wie es lief.

**Wenn Smart App Control eingeschaltet ist, startet Tasklumen wahrscheinlich nicht**, weil die Programme noch keine Codesignatur haben. Windows 11 kennt keine Ausnahme für ein einzelnes Programm. Bitte warten Sie auf eine signierte Version, und schalten Sie den Schutz nicht für uns aus. Auf anderen PCs warnt Windows beim [ersten Start](docs/INSTALL.md#the-first-start).

Laden Sie Setup oder die portable ZIP-Datei der [neuesten Version](https://github.com/solvaris-studio/tasklumen/releases/latest) herunter. Setup installiert Tasklumen für alle Benutzer oder, ohne Administrator, nur für Sie. Wenn Sie zustimmen, sucht Tasklumen einmal am Tag nach einer neuen Version und installiert sie nur, wenn Sie auf „Installieren“ klicken. Unter [Installieren, prüfen und entfernen](docs/INSTALL.md) steht, wie Sie [einen Download prüfen](docs/INSTALL.md#check-a-download) und [Tasklumen entfernen](docs/INSTALL.md#remove-it). [Richtlinie zur Codesignatur](CODE_SIGNING.md).

## Selbst bauen

Sie brauchen Windows 10 22H2 oder Windows 11 (x64 oder ARM64) und:

- [Rust](https://rustup.rs). Die richtige Version wird bei der ersten Verwendung installiert, siehe `rust-toolchain.toml`.
- Visual Studio Build Tools mit der C++-Workload und ein Windows SDK. Der Build kompiliert Shader mit `fxc.exe` aus dem SDK.

```powershell
cargo run --profile quick -p tasklumen
```

## Dokumentation

Alle hier verlinkten Dokumente des Projekts sind auf Englisch.

- [Die Befehlszeile](docs/COMMAND_LINE.md), auch für Skripte
- [Architektur](docs/ARCHITECTURE.md): die Teile und die Regeln zwischen ihnen
- [Mitwirken](CONTRIBUTING.md), [Sicherheit](SECURITY.md) und [Datenschutz](PRIVACY.md)

Der größte Teil des Codes ist mit KI-Werkzeugen geschrieben. Ein Mensch entscheidet, was aufgenommen wird, und steht dafür ein. Jede Änderung muss automatische Tests bestehen, bevor sie übernommen wird.

## Lizenz

[MIT](LICENSE-MIT) oder [Apache-2.0](LICENSE-APACHE), wie Sie möchten. `vendor/` enthält geänderte Kopien von zwei Crates von GPUI Fast, von Longbridge und Zed Industries, unter Apache-2.0 mit kleinen Teilen unter MIT; siehe [vendor/README.md](vendor/README.md).

Tasklumen ist ein unabhängiges Projekt und steht in keiner Verbindung zu Microsoft. Microsoft und Windows sind Marken der Microsoft-Unternehmensgruppe.

<!-- solvaris-links:start -->

---

<p align="center">
  <b>Von Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">Weitere Apps, Spiele und Erweiterungen</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  Dieses Projekt ist kostenlos. Wenn es Ihnen hilft, können Sie seine Entwicklung unterstützen:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
