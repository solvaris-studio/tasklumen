### Tasklumen in German: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in German: Arbeitsspeicher, Datenträger, Laufwerk, Task-Manager, Windows-Sicherheit.
### Form of address: "Sie". A button is an infinitive or a verb at the end: "Leistung zeigen", "Task beenden".
### Numbers arrive with a decimal comma and, before "%", a space that does not break.

verdict-checking = Wir prüfen, was Ihr PC gerade tut…
verdict-calm = Ihr PC läuft normal.<br/>Nichts, was wir messen können, bremst ihn.
verdict-calm-with-note = Ihr PC läuft normal.<br/>Gut zu wissen:
verdict-unsure-normal = Wir können nicht sagen, was sich langsam anfühlt. Prozessor, Arbeitsspeicher und Datenträger sehen normal aus.
verdict-unsure-busy = Ihr PC ist ausgelastet, aber kein einzelner Grund sticht heraus.
verdict-unsure-missing = { $count ->
    [one] Wir sind nicht sicher: { $count } Messwert ist gerade nicht verfügbar.
   *[other] Wir sind nicht sicher: { $count } Messwerte sind gerade nicht verfügbar.
}
verdict-unsure-back = Wir sind noch nicht sicher: Einige Messwerte fehlten bis eben.

mem-low-named = Der <res>Arbeitsspeicher</res> wird knapp: { $free } von { $total } frei.<br/><lit>{ $app }</lit> nutzt am meisten, { $size }.
mem-low-growing = Der <res>Arbeitsspeicher</res> wird knapp.<br/><lit>{ $app }</lit> ist von { $from } auf { $to } gewachsen.
mem-low = Der <lit>Arbeitsspeicher</lit> wird knapp: { $free } von { $total } frei.
mem-commit = Der <lit>Arbeitsspeicher</lit> ist fast aufgebraucht, samt dem Platz auf dem Datenträger, der als zusätzlicher Speicher dient.
mem-commit-event = Der <lit>Arbeitsspeicher</lit> war in den letzten Minuten fast aufgebraucht.
mem-growing-minutes = { $minutes ->
    [one] <lit>{ $app }</lit> braucht immer mehr <res>Arbeitsspeicher</res>: von { $from } auf { $to } in { $minutes } Minute.
   *[other] <lit>{ $app }</lit> braucht immer mehr <res>Arbeitsspeicher</res>: von { $from } auf { $to } in { $minutes } Minuten.
}
mem-growing-hours = { $hours ->
    [one] <lit>{ $app }</lit> braucht immer mehr <res>Arbeitsspeicher</res>: von { $from } auf { $to } in { $hours } Stunde.
   *[other] <lit>{ $app }</lit> braucht immer mehr <res>Arbeitsspeicher</res>: von { $from } auf { $to } in { $hours } Stunden.
}

cpu-named = Der <res>Prozessor</res> ist zu { $pct } ausgelastet.<br/><lit>{ $app }</lit> nutzt { $share }.
cpu-foreground = <lit>{ $app }</lit> arbeitet viel: Die App nutzt { $share } des <res>Prozessors</res>.
cpu-many = { $count ->
    [one] <lit>Der Prozessor</lit> ist zu { $pct } ausgelastet. { $count } App erledigt den Großteil der Arbeit.
   *[other] <lit>Der Prozessor</lit> ist zu { $pct } ausgelastet. { $count } Apps teilen sich den Großteil der Arbeit.
}
cpu-busy = <lit>Der Prozessor</lit> ist zu { $pct } ausgelastet.
cpu-driver = <lit>Der Prozessor</lit> ist mit Signalen der Hardware beschäftigt. Ein Gerät oder sein Treiber braucht vielleicht Aufmerksamkeit.

disk-busy-named = Der <res>Datenträger</res> ist voll ausgelastet.<br/><lit>{ $app }</lit> liest und schreibt am meisten, { $speed }.
disk-busy-likely = <lit>Der Datenträger</lit> ist voll ausgelastet.<br/>{ $app } scheint am meisten zu lesen und zu schreiben.
disk-busy = <lit>Der Datenträger</lit> ist voll ausgelastet, daher dauert das Öffnen von Apps und Dateien länger.
disk-slow = <lit>Ein Datenträger</lit> antwortet sehr langsam: Jede Anfrage dauert { $latency }.
disk-silent = <lit>Ein Datenträger</lit> antwortet nicht. Apps, die ihn brauchen, müssen warten.

throttle-heat = <lit>Ihr PC</lit> ist heiß und hat sich auf { $pct } seiner normalen Geschwindigkeit gedrosselt.
throttle-power = Der PC hält den <lit>Prozessor</lit> auf { $pct } seiner normalen Geschwindigkeit.
throttle-saver = <lit>Ihr PC</lit> spart Energie und läuft daher langsamer.

update-installing = <lit>Windows</lit> installiert Updates.<br/>Es nutzt { $pct } des <res>Prozessors</res>.
update-installing-disk = <lit>Windows</lit> installiert Updates.<br/>Es erledigt { $pct } des <res>Lesens und Schreibens</res>.
update-maintenance = <lit>Windows</lit> führt eine Update-Wartung durch.<br/>Es nutzt { $pct } des <res>Prozessors</res>.
update-maintenance-disk = <lit>Windows</lit> führt eine Update-Wartung durch.<br/>Es erledigt { $pct } des <res>Lesens und Schreibens</res>.
update-running = <lit>Windows</lit> installiert Updates.

av-scan = <lit>Windows-Sicherheit</lit> überprüft Ihre Dateien.<br/>Sie nutzt { $pct } des <res>Prozessors</res>.
av-scan-disk = <lit>Windows-Sicherheit</lit> überprüft Ihre Dateien.<br/>Sie erledigt { $pct } des <res>Lesens und Schreibens</res>.
av-scan-plain = <lit>Windows-Sicherheit</lit> überprüft Ihre Dateien.
av-busy = <lit>Windows-Sicherheit</lit> nutzt { $pct } des <res>Prozessors</res>.

gpu-busy = Die <res>Grafikkarte</res> ist zu { $pct } ausgelastet.<br/><lit>{ $app }</lit> nutzt sie am meisten.
gpu-busy-generic = <lit>Die Grafikkarte</lit> ist zu { $pct } ausgelastet.
gpu-memory = <lit>Der Grafikspeicher</lit> ist fast voll: { $size } von { $total }.

startup-busy = { $count ->
    [one] <lit>Ihr PC</lit> startet noch. { $count } App wird geöffnet.
   *[other] <lit>Ihr PC</lit> startet noch. { $count } Apps werden geöffnet.
}

space-critical = <lit>Laufwerk { $drive }</lit> ist voll: Nur { $free } sind frei. Windows funktioniert vielleicht nicht richtig.

net-full = <lit>Ihre Netzwerkverbindung</lit> ist voll ausgelastet, daher sind Webseiten und Downloads vielleicht langsam.
net-full-named = Ihre <res>Netzwerkverbindung</res> ist voll ausgelastet.<br/><lit>{ $app }</lit> nutzt am meisten, { $speed }.
net-loss = <lit>Ihr Netzwerk</lit> ist unzuverlässig: { $pct } der Daten mussten erneut gesendet werden.
net-offline = <lit>Ihr PC</lit> ist nicht mit dem Internet verbunden.

hung-named = <lit>{ $app }</lit> reagiert nicht.
hung-many = { $count ->
    [one] <lit>{ $count } App</lit> reagiert nicht.
   *[other] <lit>{ $count } Apps</lit> reagieren nicht.
}

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } lastet einen Teil des <res>Prozessors</res> voll aus. Schneller geht es vielleicht nicht.
disk-busy-other = <res>Laufwerk { $drive }</res> ist voll ausgelastet.
gpu-own = { $app } nutzt die ganze <res>Grafikkarte</res>. Bei Spielen und Videoarbeit ist das normal.
space-low = <res>Laufwerk { $drive }</res> ist fast voll: { $free } von { $total } frei.
update-restart = Windows braucht einen Neustart, um die Updates fertig zu installieren.

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = Das ist etwas besser als vorher. Die Meldung verschwindet, sobald es deutlich besser bleibt.
why-mem-paging = { $count ->
    [one] Windows muss { $count }-mal pro Sekunde vom Datenträger statt aus dem Arbeitsspeicher lesen. Auf diesem PC gilt der Arbeitsspeicher als knapp, wenn { $limit } oder weniger frei sind.
   *[other] Windows muss { $count }-mal pro Sekunde vom Datenträger statt aus dem Arbeitsspeicher lesen. Auf diesem PC gilt der Arbeitsspeicher als knapp, wenn { $limit } oder weniger frei sind.
}
why-mem-limit = Auf diesem PC gilt der Arbeitsspeicher als knapp, wenn { $limit } oder weniger frei sind. Apps reagieren dann vielleicht langsam.
why-mem-low-growing = { $free } von { $total } sind frei. Auf diesem PC gilt der Arbeitsspeicher als knapp, wenn { $limit } oder weniger frei sind.
why-mem-commit = { $size } von { $total } sind belegt, samt dem zusätzlichen Speicher auf dem Datenträger. Ist nichts mehr übrig, öffnen sich Apps vielleicht nicht oder schließen sich ohne Warnung.
why-mem-commit-event = Windows hat es gemeldet. Eine App hat sich vielleicht von selbst geschlossen.
why-mem-growing-service = Der Speicherbedarf ist stetig gewachsen, und fast nichts wurde zurückgegeben. Ein Neustart des PCs gibt diesen Speicher zurück.
why-mem-growing = Der Speicherbedarf der App ist stetig gewachsen, und fast nichts wurde zurückgegeben. Bei mancher Arbeit ist das normal.
why-cpu-foreground = Sie nutzen diese App gerade, daher kann das normal sein. Andere Apps müssen vielleicht warten.
why-cpu-most = Das ist mehr als alle anderen Apps zusammen. Andere Apps müssen vielleicht warten.
why-cpu-busy = Ist der Prozessor so ausgelastet, reagiert vielleicht alles langsam.
why-app-unknown = Gerade können wir nicht sehen, welche App am meisten nutzt.
why-cpu-driver-one = Ein Teil des Prozessors verbringt { $pct } seiner Zeit mit Signalen von Geräten. Normal sind nur wenige Prozent.
why-cpu-driver = Signale von Geräten beanspruchen { $pct } der Zeit des Prozessors. Normal sind nur wenige Prozent.
why-disk-silent = { $count ->
    [one] Der Datenträger ist seit { $count } Sekunde beschäftigt, ohne eine Anfrage abzuschließen. Passiert das öfter, kopieren Sie Ihre wichtigen Dateien auf einen anderen Datenträger.
   *[other] Der Datenträger ist seit { $count } Sekunden beschäftigt, ohne eine Anfrage abzuschließen. Passiert das öfter, kopieren Sie Ihre wichtigen Dateien auf einen anderen Datenträger.
}
why-disk-wait = Jede Anfrage an den Datenträger dauert { $latency }. Bei diesem Datenträger sind weniger als { $limit } normal.
why-disk-likely = Jede Anfrage an den Datenträger dauert { $latency }, normal sind weniger als { $limit }. Tasklumen kann nur schätzen, welche App es ist.
why-disk-slow = Bei Datenträger { $drive } sind weniger als { $limit } normal. Passiert das öfter, kopieren Sie Ihre wichtigen Dateien auf einen anderen Datenträger.
why-disk-slow-plain = Bei diesem Datenträger sind weniger als { $limit } normal. Passiert das öfter, kopieren Sie Ihre wichtigen Dateien auf einen anderen Datenträger.
why-throttle-heat = Der Prozessor arbeitet langsamer, bis er abgekühlt ist. Solange läuft jede App langsamer.
why-throttle-power-battery = Der PC läuft mit Akku, und viele Laptops sind dann langsamer. Das Ladegerät anzuschließen kann helfen.
why-throttle-power = Mögliche Gründe sind Hitze, ein schwaches Ladegerät, die Energieeinstellungen oder eine Grenze des Herstellers des PCs.
why-throttle-power-desktop = Mögliche Gründe sind Hitze, die Energieeinstellungen oder eine Grenze des Herstellers des PCs.
why-throttle-saver = Windows ist auf Energiesparen eingestellt. Der Akku steht bei { $pct }.
why-throttle-saver-on = Windows ist auf Energiesparen eingestellt. Das können Sie jederzeit ändern.
why-update-long = Das dauert länger als üblich. Ein Neustart des PCs kann helfen.
why-update = Updates brauchen den PC eine Weile und werden dann von selbst fertig. Sie können weiterarbeiten.
why-av-scan = Eine Überprüfung braucht den PC eine Weile und wird dann von selbst fertig. Sie können weiterarbeiten.
why-av-busy = Windows-Sicherheit prüft jede Datei, die Apps öffnen oder ändern. Viele Dateien zu kopieren oder zu entpacken hält sie daher beschäftigt.
why-gpu-shared = Keine einzelne App nutzt den Großteil.
why-gpu-busy-one = Videos und Fenster auf dieser Karte ruckeln solange vielleicht. Ihr PC hat noch eine weitere Karte.
why-gpu-busy = Solange ruckeln Videos und andere Apps vielleicht.
why-gpu-memory = Ist nichts mehr übrig, ruckeln Spiele und Videos vielleicht.
why-startup = Das wird meist nach ein paar Minuten besser.
why-space = Windows braucht hier freien Platz für Updates und für seine eigenen Dateien.
why-space-memory = Windows nutzt freien Platz hier als zusätzlichen Arbeitsspeicher.
why-net-full-service = Die Verbindung überträgt gerade { $speed } von { $limit }. Welche App sie nutzt, lässt sich nur mit dem Tasklumen-Dienst zeigen.
why-net-full = Die Verbindung überträgt gerade { $speed } von { $limit }.
why-net-loss = Häufige Gründe sind ein schwaches WLAN-Signal, ein lockeres Kabel oder ein ausgelasteter Router.
why-net-offline = Prüfen Sie das Kabel oder die WLAN-Verbindung. Apps, die kein Internet brauchen, funktionieren weiter.
why-hung-seconds = { $count ->
    [one] Das Fenster reagiert seit { $count } Sekunde nicht. Die App wird vielleicht noch mit ihrer Arbeit fertig.
   *[other] Das Fenster reagiert seit { $count } Sekunden nicht. Die App wird vielleicht noch mit ihrer Arbeit fertig.
}
why-hung-minutes = { $minutes ->
    [one] Das Fenster reagiert seit { $minutes } Minute nicht. Die App wird vielleicht noch mit ihrer Arbeit fertig.
   *[other] Das Fenster reagiert seit { $minutes } Minuten nicht. Die App wird vielleicht noch mit ihrer Arbeit fertig.
}
why-hung-hours = { $hours ->
    [one] Das Fenster reagiert seit { $hours } Stunde nicht.
   *[other] Das Fenster reagiert seit { $hours } Stunden nicht.
}
why-hung-many = Sie werden vielleicht noch mit ihrer Arbeit fertig.
why-unsure-over = Gerade sehen Prozessor, Arbeitsspeicher und Datenträger wieder normal aus.
why-unsure-cpu-one = In den letzten 20 Sekunden war der Prozessor zu { $pct } ausgelastet, mehr als die Hälfte davon durch eine App. Andere Apps reagieren vielleicht etwas langsamer.
why-unsure-cpu = In den letzten 20 Sekunden war der Prozessor im Schnitt zu { $pct } ausgelastet. Apps reagieren vielleicht etwas langsamer.
why-unsure-disk = In den letzten 20 Sekunden war der Datenträger { $pct } der Zeit beschäftigt, und jede Anfrage dauerte { $latency }. Dateien zu öffnen und zu speichern dauert vielleicht länger.
why-unsure-mem = In den letzten 20 Sekunden waren { $free } von { $total } Arbeitsspeicher frei. Der Wechsel zwischen Apps dauert vielleicht länger.
why-unsure-missing = Es fehlen: { $names }.
why-unsure-back = Alle Messwerte sind zurück. Das dauert noch ein paar Sekunden.
why-unsure-speed = Aber der PC hält den Prozessor auf { $pct } seiner normalen Geschwindigkeit. Vielleicht spüren Sie das.
why-unsure-low = Aber der Prozessor ist zu { $pct } ausgelastet, teils mit Arbeit, die anderen Apps den Vortritt lässt. Vielleicht spüren Sie das.
why-unsure-also = Die Zeile darunter hat vielleicht damit zu tun. Wenn nicht, zeichnen Sie eine Minute auf, während es sich langsam anfühlt.
why-unsure-normal = Wenn Sie können, zeichnen Sie eine Minute auf, während es sich langsam anfühlt. Wer Ihnen hilft, sieht in der Datei, was passiert ist.

## The names of missing readings, for $names and for the full list.

list-join = { $first }, { $second }
reading-processor = Prozessor
reading-memory = Arbeitsspeicher
reading-disk = Datenträger
reading-network = Netzwerk
reading-graphics = Grafikkarte
reading-hung = Apps, die nicht reagieren
reading-services = Windows-Dienste
reading-events = Windows-Ereignisse
reading-power = Energie- und Geschwindigkeitsgrenzen

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = { $count ->
    [one] Sehr sicher, { $count } Sekunde lang gemessen.
   *[other] Sehr sicher, { $count } Sekunden lang gemessen.
}
sure-medium-seconds = { $count ->
    [one] Ziemlich sicher, { $count } Sekunde lang gemessen.
   *[other] Ziemlich sicher, { $count } Sekunden lang gemessen.
}
sure-high-minutes = { $count ->
    [one] Sehr sicher, { $count } Minute lang gemessen.
   *[other] Sehr sicher, { $count } Minuten lang gemessen.
}
sure-medium-minutes = { $count ->
    [one] Ziemlich sicher, { $count } Minute lang gemessen.
   *[other] Ziemlich sicher, { $count } Minuten lang gemessen.
}
sure-high-hours = { $count ->
    [one] Sehr sicher, { $count } Stunde lang gemessen.
   *[other] Sehr sicher, { $count } Stunden lang gemessen.
}
sure-medium-hours = { $count ->
    [one] Ziemlich sicher, { $count } Stunde lang gemessen.
   *[other] Ziemlich sicher, { $count } Stunden lang gemessen.
}
sure-high-reported = Sehr sicher, von Windows gemeldet.
sure-medium-reported = Ziemlich sicher, von Windows gemeldet.
sure-early = { $needed ->
    [one] Vorläufiges Ergebnis, es wird noch gemessen: { $count } von { $needed } Sekunde.
   *[other] Vorläufiges Ergebnis, es wird noch gemessen: { $count } von { $needed } Sekunden.
}
sure-early-once = { $count ->
    [one] Vorläufiges Ergebnis, nur { $count } Sekunde lang gemessen.
   *[other] Vorläufiges Ergebnis, nur { $count } Sekunden lang gemessen.
}
label-early = Vorläufiges Ergebnis, es wird noch gemessen
label-ended = Das war gerade eben, es wird neu gemessen
measured-seconds = { $count ->
    [one] { $count } Sekunde lang gemessen.
   *[other] { $count } Sekunden lang gemessen.
}
measured-minutes = { $count ->
    [one] { $count } Minute lang gemessen.
   *[other] { $count } Minuten lang gemessen.
}
measured-hours = { $count ->
    [one] { $count } Stunde lang gemessen.
   *[other] { $count } Stunden lang gemessen.
}
checking-progress = { $needed ->
    [one] { $count } von { $needed } Sekunde
   *[other] { $count } von { $needed } Sekunden
}

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = Gibt etwa { $size } frei. Speichern Sie vorher Ihre Arbeit darin, nicht jede App fragt nach.
note-close-processor = Gibt etwa { $share } des Prozessors frei. Speichern Sie vorher Ihre Arbeit darin, nicht jede App fragt nach.
note-close = Speichern Sie vorher Ihre Arbeit darin, nicht jede App fragt nach.
note-reopen = Speichern Sie vorher Ihre Arbeit darin, nicht jede App fragt nach. Neu geöffnet braucht die App meist weniger Arbeitsspeicher.
note-hung-explorer = Besser noch etwas warten. Wenn Sie ihn beenden, schließen sich auch die Taskleiste und der Desktop.
note-hung = Dort können Sie die App beenden. Nicht gespeicherte Arbeit geht dann verloren.
note-hung-many = Dort können Sie sie beenden. Nicht gespeicherte Arbeit geht dann verloren.
note-processes = Zeigt alle Apps, die am stärksten ausgelasteten zuerst.
note-processes-plain = Zeigt alle Apps und was sie nutzen.
note-startup = Dort wählen Sie, welche Apps bei der Anmeldung starten.
note-settings-update = Dort können Sie Updates aussetzen.
note-settings-maintenance = Dort sehen Sie, welche Updates installiert wurden.
note-settings-scan = Dort sehen Sie die Überprüfungen von Windows-Sicherheit.
note-settings-security = Dort sehen Sie, was Windows-Sicherheit gerade tut.
note-settings-saver = Dort können Sie das Energiesparen ausschalten.
note-settings-storage = Dort zeigt Windows, was Platz belegt.
note-settings-network = Dort können Sie die Verbindung prüfen.
note-cooling = Zeigt ein paar einfache Dinge, die helfen können.
note-record = Nichts wird gesendet. Die Aufnahme bleibt nur, wenn Sie sie speichern.
action-ask-close = { $app } zum Schließen auffordern
action-show-app = Diese App zeigen
action-about-service = Über den Dienst
action-show-memory = Zeigen, was Arbeitsspeicher nutzt
action-show-processes = Apps nach Nutzung zeigen
action-show-details = Prozessdetails zeigen
action-show-performance = Leistung zeigen
action-show-startup = Autostart-Apps zeigen
action-open-settings = Windows-Einstellungen öffnen
action-open-security = Windows-Sicherheit öffnen
action-cooling-help = Tipps zum Kühlen zeigen
action-record = Eine Minute auf diesem PC aufzeichnen
action-feels-slow = Es fühlt sich noch langsam an
nav-look-back = Rückblick

## The picture (proof.md 6).

title-windows-update = Windows Update
title-windows-security = Windows-Sicherheit
chart-disk = Der Datenträger in der letzten Minute
now-in-all = insgesamt
now-no-app = von keiner App genutzt
now-ago-minutes = { $minutes ->
    [one] vor { $minutes } Min.
   *[other] vor { $minutes } Min.
}
now-ago-hours = { $hours ->
    [one] vor { $hours } Std.
   *[other] vor { $hours } Std.
}

## The last hour on the calm page (proof.md 7).

now-hour-line = Über dieser Linie kann sich ein PC langsam anfühlen
now-hour-gap-before = Nichts aufgezeichnet
now-hour-gap = Tasklumen lief nicht
now-hour-gap-inside = Hier wurde nichts gemessen
span-seconds = { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}
span-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
span-hours = { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
}

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what }: { $app }
short-with-app-likely = { $what }, wahrscheinlich { $app }
short-memory = Arbeitsspeicher knapp
short-commit = Arbeitsspeicher fast aufgebraucht
short-growing = Wachsender Speicherbedarf
short-processor = Prozessor ausgelastet
short-driver = Prozessor mit Geräten beschäftigt
short-one-core = Ein Teil des Prozessors voll ausgelastet
short-disk = Datenträger ausgelastet
short-drive-busy = Laufwerk { $drive } ausgelastet
short-disk-slow = Langsamer Datenträger
short-heat = Durch Hitze gedrosselt
short-power = Durch eine Energiegrenze gedrosselt
short-saver = Energiesparen an
short-update = Windows-Updates
short-restart = Neustart für Updates nötig
short-scan = Sicherheitsüberprüfung
short-security = Windows-Sicherheit beschäftigt
short-graphics = Grafikkarte ausgelastet
short-graphics-memory = Grafikspeicher fast voll
short-startup = PC startet
short-space-low = Laufwerk { $drive } fast voll
short-space = Laufwerk { $drive } voll
short-network = Netzwerk voll ausgelastet
short-loss = Unzuverlässiges Netzwerk
short-offline = Kein Internet
short-hung = App reagiert nicht
short-hung-many = Apps reagieren nicht
short-calm = Läuft normal
short-unsure = Ausgelastet, Grund unklar
short-no-reading = Messwerte fehlen
short-marked-slow = Als langsam markiert
short-checking = Wird geprüft

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = Der <res>Prozessor</res> ist zu { $pct } ausgelastet und wird auf { $limit } seiner normalen Geschwindigkeit gehalten.
head-processor-low = Der <res>Prozessor</res> ist zu { $pct } ausgelastet, teils mit Arbeit, die anderen Apps den Vortritt lässt.
head-processor-normal = Der <res>Prozessor</res> ist zu { $pct } ausgelastet. Das ist normal.
head-processor = Der <res>Prozessor</res> ist zu { $pct } ausgelastet.
head-memory-low = Der <res>Arbeitsspeicher</res> wird knapp: { $free } von { $total } frei.
head-memory-commit = Der <res>Arbeitsspeicher</res> ist fast aufgebraucht: { $size } von { $total } belegt, samt dem zusätzlichen Speicher auf dem Datenträger.
head-memory-normal = <res>Arbeitsspeicher</res>: { $free } von { $total } frei. Das reicht.
head-memory = <res>Arbeitsspeicher</res>: { $free } von { $total } frei.
head-disk-silent = { $count ->
    [one] <res>Datenträger { $drive }</res> ist seit { $count } Sekunde beschäftigt, ohne eine Anfrage abzuschließen.
   *[other] <res>Datenträger { $drive }</res> ist seit { $count } Sekunden beschäftigt, ohne eine Anfrage abzuschließen.
}
head-disk-plain = <res>Datenträger { $drive }</res> ist { $pct } der Zeit beschäftigt.
head-disk-fast = <res>Datenträger { $drive }</res> ist { $pct } der Zeit beschäftigt und antwortet schnell: { $latency } pro Anfrage.
head-disk-normal = <res>Datenträger { $drive }</res> ist { $pct } der Zeit beschäftigt. Das ist normal.
head-disk = <res>Datenträger { $drive }</res> ist { $pct } der Zeit beschäftigt. Jede Anfrage dauert { $latency }.
head-network-full = <res>{ $name }</res> überträgt { $speed } von { $limit }.
head-network-loss = <res>{ $name }</res> ist unzuverlässig: { $pct } der Daten mussten erneut gesendet werden.
head-network = <res>{ $name }</res>: Empfangen { $down }, Senden { $up }.
head-graphics-memory = <res>{ $name }</res> hat kaum noch Speicher frei: { $size } von { $total } belegt.
head-graphics-normal = <res>{ $name }</res> ist zu { $pct } ausgelastet. Das ist normal.
head-graphics = <res>{ $name }</res> ist zu { $pct } ausgelastet.
head-missing = <res>{ $name }</res>: gerade kein Messwert.

## The lines in the charts (proof.md 11).

line-busy = Ab hier sehr ausgelastet
line-low = Ab hier fast voll
line-slow = Ab hier langsam: { $limit }
line-full = Gilt ab hier als voll: { $limit }

## The processes inside an app (proof.md 12).

role-main = Hauptprozess
row-window-more = { $count ->
    [one] { $title } und { $count } weiteres
   *[other] { $title } und { $count } weitere
}
row-more = { $count ->
    [one] { $count } weiterer Prozess
   *[other] { $count } weitere Prozesse
}
