## Download und erster Start

### Welche Datei brauche ich? {#which-file}

Die meisten PCs sind x64. Was für einer Ihrer ist, steht unter Einstellungen > System > Info. Setup installiert Tasklumen für alle Benutzer des PCs, wofür Windows nach einem Administrator fragt, oder nur für Sie, ohne Administrator. Die portable Kopie ist eine ZIP-Datei: Entpacken Sie sie und starten Sie `tasklumen.exe`. Die Dateien finden Sie auf der [Startseite](/#download).

### Welche Versionen von Windows werden unterstützt? {#windows}

Windows 10 22H2 oder Windows 11, x64 oder ARM64. Unter Windows 10 ist Tasklumen noch nicht getestet. Ein [Bericht]({repo}/issues/new/choose) von dort hilft daher, auch wenn alles funktioniert.

### Windows meldet „Der Computer wurde durch Windows geschützt“ {#smartscreen}

Die Dateien sind noch nicht signiert, deshalb kennt Windows sie nicht. Wenn Sie die Datei von dieser Website oder von unserer [Seite der Versionen]({repo}/releases) heruntergeladen haben und fortfahren möchten, wählen Sie *Weitere Informationen* und dann *Trotzdem ausführen*. Auf einem Firmen-PC kann die Firma das verbieten.

Wie Sie prüfen, ob Sie die von uns veröffentlichte Datei haben, steht in der [Richtlinie zur Codesignatur](/code-signing-policy/).

### Tasklumen startet nicht, und Smart App Control ist eingeschaltet {#smart-app-control}

Smart App Control (die intelligente App-Steuerung) ist ein Teil von Windows 11. Es blockiert Programme ohne Signatur, die es nicht kennt, und lässt keine Ausnahme für ein einzelnes Programm zu. Bitte warten Sie auf eine signierte Version. Schalten Sie den Schutz nicht für uns aus.

### Mein Virenschutz meldet Tasklumen {#antivirus}

Neue Programme, die erst wenige Leute haben, werden manchmal irrtümlich gemeldet. Schalten Sie den Virenschutz nicht für uns aus. Bitte [teilen Sie uns mit]({repo}/issues/new/choose), wie er heißt, welchen Namen die Erkennung hat und welche Version von Tasklumen Sie nutzen.

### Jemand bittet mich, einen Befehl einzufügen {#commands}

Das sind nicht wir. Niemand vom Projekt wird Sie von sich aus anschreiben und bitten, einen Befehl einzufügen, einen Schutz von Windows auszuschalten oder ein Zertifikat zu installieren. Tasklumen wird nur an einem Ort veröffentlicht: bei den [Versionen auf GitHub]({repo}/releases).

## Im Alltag

### Wie öffne ich es schnell? {#shortcut}

Wenn Sie das Fenster zum ersten Mal schließen, fragt Tasklumen, ob es im Infobereich bleiben soll. Solange es dort ist, öffnet Strg+Alt+Esc das Fenster, und an Windows ändert sich nichts.

### Kann es sich anstelle des Windows-Task-Managers öffnen? {#instead}

Ja, in der Kopie, die Setup für alle Benutzer installiert. Schalten Sie in den Einstellungen unter „Task-Manager“ die Option „Stattdessen Tasklumen öffnen“ ein. Dann öffnen Strg+Umschalt+Esc und das Menü der Taskleiste Tasklumen. Windows fragt zuerst nach einem Administrator.

Dafür ändert sich ein Wert in der Registrierung, und zwei geplante Aufgaben bringen den Windows-Task-Manager zurück, falls Tasklumen beschädigt ist. Der Windows-Task-Manager selbst wird nicht geändert. Auch Schadsoftware nutzt diesen Wert, deshalb melden oder entfernen ihn manche Sicherheitsprogramme. Sie können das jederzeit wieder ausschalten.

### Tasklumen sagt, mein PC läuft normal, aber er fühlt sich langsam an {#still-slow}

Tasklumen nennt einen Grund nur, wenn es ihn messen kann. Wählen Sie auf der Seite „Jetzt“ die Schaltfläche „Es fühlt sich noch langsam an“. Mit „Eine Minute auf diesem PC aufzeichnen“ entsteht dann eine Aufnahme, die Sie speichern und an einen [Bericht]({repo}/issues/new/choose) anhängen können. Darin heißen Ihre Apps App-A, App-B und so weiter.

### Warum fehlt die Temperatur des Prozessors? {#temperature}

Auf vielen PCs kann sie nur ein Treiber lesen, und Tasklumen installiert keinen. Ein Wert, den es nicht lesen kann, wird als fehlend gezeigt, nie als null.

### Welche Sprachen spricht es? {#languages}

Die Anzeigesprache von Windows, wenn Tasklumen sie kennt, sonst Englisch. Es kennt Englisch, Hebräisch, Deutsch, Spanisch, Französisch, Portugiesisch, Russisch, Chinesisch und Japanisch.

### Funktioniert es mit einem Screenreader? {#screen-reader}

Mit der Sprachausgabe von Windows, und zwar auf jeder Seite, in den Fragen, den Menüs, dem kleinen Fenster am Infobereich und im Widget. Es richtet sich auch nach den Kontrastdesigns von Windows. Näheres steht unter [Neuigkeiten](/whats-new/).

## Aktualisieren und entfernen

### Wie aktualisiere ich es? {#update}

Wenn Sie in Setup oder in den Einstellungen zugestimmt haben, fragt Tasklumen GitHub einmal am Tag nach einer neuen Version. Es installiert sie nur, wenn Sie auf „Installieren“ klicken. Sie können auch das neue Setup herunterladen und starten. Es setzt die neue Version an die Stelle der alten, auch während Tasklumen geöffnet ist, und Ihre Einstellungen und der Verlauf bleiben erhalten. Versionen vor 1.0.0 suchen nicht nach neuen. Installieren Sie 1.0.0 daher einmal von Hand darüber.

### Wie entferne ich es? {#remove}

Öffnen Sie in Windows Einstellungen > Apps und entfernen Sie Tasklumen. Es fragt, ob auch Ihre Einstellungen und der Verlauf gelöscht werden sollen. Bei einer portablen Kopie schalten Sie in ihren Einstellungen „Mit Windows starten“ aus, falls Sie es eingeschaltet hatten, beenden sie und löschen ihren Ordner.

## Ihre Daten

### Sendet es etwas? {#sends}

Nur wenn Sie der Suche nach Updates zustimmen: Dann fragt es GitHub einmal am Tag nach der neuesten Version, und GitHub sieht Ihre IP-Adresse. Näheres steht auf der Seite [Datenschutz](/privacy/).

### Wo liegt der Verlauf? {#history}

In `%LOCALAPPDATA%\Tasklumen`, bei einer portablen Kopie neben dem Programm. In den Einstellungen können Sie ihn ausschalten, anhalten, 1, 7 oder 30 Tage lang aufbewahren oder löschen.

## Etwas stimmt nicht

### Wo melde ich ein Problem? {#report}

[Auf GitHub]({repo}/issues/new/choose). Das Formular fragt nach der Version, die in den Einstellungen steht, und nach der Ausgabe von `tl doctor`. Die Beiträge dort sind öffentlich, lassen Sie also Namen von Dateien und Personen weg. Für ein Sicherheitsproblem nutzen Sie bitte das [private Formular]({repo}/security/advisories/new).
