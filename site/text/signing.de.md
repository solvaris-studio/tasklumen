## Richtlinie zur Codesignatur (Code signing policy) {#code-signing-policy}

Die Dateien sind noch nicht mit einem Zertifikat für Codesignatur signiert, deshalb warnt Windows vielleicht vor ihnen. Solange bei einer Version nichts anderes steht, trägt keine Datei von Tasklumen eine Codesignatur. Diese Seite ändert sich an dem Tag, an dem das nicht mehr stimmt.

Wir haben uns bei der [SignPath Foundation](https://signpath.org) um kostenlose Codesignatur für Open Source beworben.

Was Windows vielleicht zeigt und was Sie bitte nicht ausschalten, steht unter [Vor dem ersten Start](/#first-start).

## Einen Download prüfen {#check-a-download}

Sie können prüfen, ob Sie die von uns veröffentlichte Datei haben. Vergleichen Sie ihren SHA-256-Wert mit dem auf der [Startseite](/#check) oder dem in `SHA256SUMS.txt`, das auf der Seite der Version neben der Datei liegt:

```
Get-FileHash .\tasklumen-setup-x64.exe
```

GitHub baut jedes Programm aus dem öffentlichen Quellcode und bewahrt einen Nachweis darüber auf, welche Datei aus welchem Quellcode entstanden ist. Mit der Befehlszeile von GitHub können Sie ihn abfragen:

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

Beides zeigt, woher die Datei kommt. Es beweist nicht, dass ein Programm harmlos ist. [Der Quellcode ist öffentlich]({repo}).

## Was die Programme senden {#what-the-programs-send}

Nichts ohne Ihre Zustimmung. Näheres steht auf der Seite [Datenschutz](/privacy/).
