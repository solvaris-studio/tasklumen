### Tasklumen in German: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in German, and "Sie". A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.

## Navigation and title bar

nav-now = Jetzt
nav-processes = Prozesse
nav-performance = Leistung
nav-history = App-Verlauf
nav-startup = Autostart-Apps
nav-users = Benutzer
nav-details = Details
nav-services = Dienste
nav-settings = Einstellungen
nav-fold = Nur Symbole zeigen
nav-unfold = Namen zeigen
search = Prozesse suchen
search-history = Apps suchen
search-startup = Autostart-Apps suchen
search-users = Benutzer suchen
search-services = Dienste suchen
search-settings = Einstellungen suchen
search-short = Suchen
search-clear = Suche löschen
window-minimize = Minimieren
window-maximize = Maximieren
window-restore = Wiederherstellen
window-close = Schließen
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = Das ist eine Demo. Auf einem echten PC öffnet sich hier ein anderes Fenster.
demo-saves-nothing = Die Demo speichert keine Dateien.

## Resources. The same five words everywhere.

resource-processor = Prozessor
resource-memory = Arbeitsspeicher
resource-disk = Datenträger
resource-network = Netzwerk
resource-graphics = Grafik

## Now

also = Außerdem:
now-others = alle anderen
now-free = frei
now-recommended = empfohlen
now-now = jetzt
now-ago = vor { $seconds } s
now-hour = Die letzte Stunde, Minute für Minute
now-hour-event = { $time } { $title }, { $length }
now-asked = Aufgefordert. { $app } wartet vielleicht auf Ihre Antwort.
now-closed = { $app } wurde geschlossen.
evidence-open = Zeigen, was gemessen wurde
evidence-title = Was gemessen wurde
evidence-reading = Messwert
evidence-value = Wert
evidence-limit = Grenze
evidence-held = Dauer
evidence-seconds = { $count } s
evidence-minutes = { $count } Min.
evidence-hours = { $count } Std.

## The readings in this table.

evidence-processor = Prozessor
evidence-interrupts = Signale der Hardware
evidence-one-part = Ein Teil des Prozessors
evidence-speed = Geschwindigkeit des Prozessors
evidence-free = Freier Arbeitsspeicher
evidence-paging = Auslagerung auf den Datenträger
evidence-taken = Arbeitsspeicher samt dem Teil auf dem Datenträger
evidence-grown = Wachstum ihres Speichers
evidence-disk = Datenträger
evidence-latency = Dauer jeder Anfrage
evidence-space = Freier Platz
evidence-graphics = Grafikkarte
evidence-graphics-memory = Grafikspeicher
evidence-down = Empfangen
evidence-up = Senden
evidence-resent = Erneut gesendete Daten
evidence-work = Ihr Anteil am Prozessor
evidence-work-disk = Ihr Anteil am Lesen und Schreiben
evidence-opening = Apps, die geöffnet werden
evidence-hung = Reagiert nicht

## The same, where Windows said it. They have no value and no limit.

evidence-offline = Keine Internetverbindung
evidence-restart = Windows wartet auf einen Neustart
evidence-update = Windows installiert Updates
evidence-scan = Windows-Sicherheit überprüft
evidence-warned = Windows hat gewarnt: Arbeitsspeicher knapp
evidence-slowed = Windows meldet: Der PC drosselt sich
evidence-heat = Windows meldet: Der PC ist heiß

## The pictures on Now: their headings, and the words at a line.

chart-speed = Geschwindigkeit in der letzten Minute
chart-network = Das Netzwerk in der letzten Minute
chart-network-loss = Erneut gesendete Daten in der letzten Minute
chart-interrupts = Signale der Hardware in der letzten Minute
chart-latency = Dauer jeder Anfrage in der letzten Minute
chart-graphics = Die Grafikkarte in der letzten Minute
chart-graphics-memory = Grafikspeicher
chart-memory-over = Arbeitsspeicher von { $app } in { $time }
chart-space = Freier Platz auf Laufwerk { $drive }
line-normal-speed = Normale Geschwindigkeit
line-interrupts = Ab hier zu viele: { $limit }
line-loss = Ab hier unzuverlässig: { $limit }
device-disk = Datenträger { $drive }

## One minute is recorded

now-recording = { $count } von { $total } Sekunden aufgezeichnet
now-recording-stop = Beenden
now-recording-show = Aufnahme zeigen
now-recording-save = Als Datei speichern

## Cooling tips, the page behind the button of throttle-heat

cooling-title = Tipps zum Kühlen
cooling-surface = Stellen Sie den PC auf eine harte, ebene Fläche, damit Luft hineinkommt.
cooling-vents = Entfernen Sie den Staub aus den Lüftungsschlitzen.
cooling-fan = Prüfen Sie, ob sich der Lüfter dreht.
cooling-apps = Schließen Sie die am stärksten ausgelasteten Apps, bis der PC abgekühlt ist.

## Processes

processes-count = { $count ->
    [one] { $count } Prozess
   *[other] { $count } Prozesse
}
processes-none = { $count ->
    [one] { $count } Prozess nutzt { $size } Arbeitsspeicher.
   *[other] { $count } Prozesse nutzen { $size } Arbeitsspeicher.
}
processes-selected = { $count ->
    [one] { $app } nutzt { $size } Arbeitsspeicher.
   *[other] { $app } nutzt { $size } Arbeitsspeicher in { $count } Prozessen.
}
processes-selected-one = { $name } (PID { $pid }) nutzt { $size } Arbeitsspeicher.
processes-selected-many = { $count } Apps nutzen zusammen { $size } Arbeitsspeicher.
processes-found = { $count ->
    [0] Nichts passt zu „{ $text }“.
    [one] { $count } Prozess passt zu „{ $text }“.
   *[other] { $count } Prozesse passen zu „{ $text }“.
}
processes-hits = { $hits } von { $total }
processes-show-all = Alle { $count } Prozesse zeigen
processes-ask-close = Zum Schließen auffordern
processes-ask-close-many = { $count } Apps zum Schließen auffordern
processes-ask-none = Es hat kein Fenster, das sich schließen könnte.
processes-ask-not = Tasklumen kann diese App nicht zum Schließen auffordern.
processes-end = Task beenden
processes-end-many = { $count } Tasks beenden
processes-run = Neuen Task ausführen
processes-columns = Spalten wählen
processes-part-of-windows = Teil von Windows
processes-name = Name
processes-group-apps = Apps
processes-group-background = Hintergrund
processes-group-windows = Windows
processes-more = { $count } weitere, jeweils unter { $size }
processes-shared = Treiber und gemeinsamer Speicher
role-page = Seite
role-extension = Erweiterung
role-graphics = Grafik
role-network = Netzwerk
role-storage = Datenspeicher
role-audio = Ton
role-video = Video
role-printing = Drucken
role-crash-reports = Absturzberichte
role-helper = Helfer
processes-state-efficiency = Effizienzmodus
processes-state-paused = Angehalten
processes-state-not-responding = Reagiert nicht
processes-state-update = Installiert ein Update

## The menu of a row, and the question before "End task"

menu-ask-close = Zum Schließen auffordern
menu-end = Task beenden
menu-end-tree = Task und alles, was er gestartet hat, beenden
menu-efficiency-on = Effizienzmodus einschalten
menu-efficiency-off = Effizienzmodus ausschalten
menu-details = Details zeigen
menu-file = Dateispeicherort öffnen
menu-copy = Name und PID kopieren
end-title = { $app } beenden?
end-title-one = { $app } (PID { $pid }) beenden?
end-title-many = { $count } Tasks beenden?
end-text = Es kann nicht nachfragen, ob gespeichert werden soll. Nicht gespeicherte Arbeit geht verloren.
end-text-many = Sie können nicht nachfragen, ob gespeichert werden soll. Nicht gespeicherte Arbeit geht verloren.
end-text-started = Damit endet auch alles, was es gestartet hat, zusammen { $count } Prozesse. Sie können nicht nachfragen, ob gespeichert werden soll. Nicht gespeicherte Arbeit darin geht verloren.
end-text-windows = Das ist ein Teil von Windows. Windows funktioniert dann vielleicht nicht mehr oder startet neu.
end-cancel = Abbrechen
end-failed = { $app } konnte nicht beendet werden. Windows lässt das nicht zu.
efficiency-failed = Der Effizienzmodus von { $app } konnte nicht geändert werden. Windows lässt das nicht zu.
file-failed = Die Programmdatei von { $app } konnte nicht gezeigt werden.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = { $reading } kann nicht gelesen werden
missing-not-sampled = Wird gemessen
missing-not-supported = Auf diesem PC nicht verfügbar
missing-needs-service = Braucht den Tasklumen-Dienst
missing-access-denied = Windows lässt das nicht zu
missing-source-failed = Konnte nicht gelesen werden
missing-paused = Angehalten, um Energie zu sparen
missing-partial-title = Mindestens { $value }
missing-partial = { $count ->
    [one] { $count } Prozess kann nicht gelesen werden: { $reason }
   *[other] { $count } Prozesse können nicht gelesen werden: { $reason }
}

## Performance

range-minute = 1 Minute
range-ten-minutes = 10 Minuten
range-hour = 1 Stunde
range-day = 24 Stunden
range-later = Längere Zeiträume kommen mit dem Verlauf der letzten 30 Tage.
performance-stat = Niedrigster { $low }, Mittel { $mean }, höchster { $high }
performance-busiest = Gerade am stärksten ausgelastet
performance-show-processes = In Prozesse zeigen
performance-cores = { $cores } Kerne, je zwei Threads
performance-cores-plain = { $cores } Kerne
performance-cores-fast = { $cores } schnelle Kerne
performance-cores-efficient = { $cores } effiziente Kerne
performance-cores-note = Die Linie über einer Säule ist die höchste Auslastung der letzten Minute.
performance-nothing = Kein Messwert in dieser Zeit
performance-minute = { $name } in der letzten Minute
performance-network-service = Welche App das Netzwerk nutzt, lässt sich nur mit dem Tasklumen-Dienst zeigen.
performance-wifi = WLAN-Name und Signal zeigen
performance-map = Was im Arbeitsspeicher ist
performance-map-rest = { $count } weitere
performance-map-free = Frei
performance-map-shared = Treiber, gemeinsam
fact-speed = Geschwindigkeit
fact-base-speed = Grundgeschwindigkeit
fact-processes = Prozesse
fact-threads = Threads
fact-handles = Handles
fact-uptime = Läuft seit
fact-cache = Cache L1, L2, L3
fact-temperature = Temperatur
fact-available = Verfügbar
fact-cached = Im Cache
fact-committed = Zugesichert
fact-read-back = Vom Datenträger zurückgelesen
fact-paged-pool = Ausgelagerter Pool
fact-non-paged-pool = Nicht ausgelagerter Pool
fact-slots = Belegte Steckplätze
fact-answer-time = Antwortzeit
fact-free-space = Freier Platz
fact-type = Typ
fact-read = Gelesen
fact-written = Geschrieben
fact-in-use = In Verwendung
fact-received = Empfangen
fact-sent = Gesendet
fact-link-speed = Verbindungsgeschwindigkeit
fact-adapter = Adapter
fact-ipv4 = IPv4-Adresse
fact-ipv6 = IPv6-Adresse
fact-graphics-memory = Grafikspeicher
fact-fan = Lüfter
fact-power = Leistung

services-title = { $running } von { $count } Diensten laufen.
services-is-running = { $name } läuft.
services-is-stopped = { $name } ist beendet.
services-is-starting = { $name } wird gestartet.
services-is-stopping = { $name } wird beendet.
services-is-paused = { $name } ist angehalten.
services-count = { $count ->
    [one] { $count } Dienst
   *[other] { $count } Dienste
}
services-name = Name
services-what = Was er tut
services-state = Status
services-starts = Start
services-pid = PID
services-start = Starten
services-stop = Beenden
services-restart = Neu starten
services-reading = Die Dienste werden gelesen…
services-failed = Die Dienste konnten nicht gelesen werden.
services-unchanged = Auf diesem PC wurde nichts geändert.
services-no-pid = Es gibt keine PID. Dieser Dienst läuft nicht.
services-no-description = Es gibt keine Beschreibung. Der Hersteller dieses Dienstes hat keine geschrieben.
service-running = Wird ausgeführt
service-stopped = Beendet
service-starting = Wird gestartet…
service-stopping = Wird beendet…
service-paused = Angehalten
service-pausing = Wird angehalten…
service-resuming = Wird fortgesetzt…
service-start-automatic = Automatisch
service-start-delayed = Automatisch, verzögert
service-start-manual = Bei Bedarf
service-start-disabled = Ausgeschaltet

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = Windows um einen Administrator bitten?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows fragt jetzt, und einmal genügt, bis Tasklumen beendet wird. Solange der Administratorzugriff besteht, könnten andere Programme in Ihrem Konto ihn über Tasklumen nutzen: Geben Sie ihn mit dem Schild in der Titelleiste oder im Menü des Symbols ab, wenn Sie fertig sind. Sie sehen, was sich ändert, bevor sich etwas ändert.
admin-explain-go = Windows fragen
admin-explain-service = Dienste zu starten und zu beenden braucht einen.
admin-explain-startup = Eine App, die für alle Benutzer startet, umzuschalten braucht einen.
admin-go-start = Starten
admin-go-stop = Beenden
admin-go-restart = Neu starten
admin-go-enable = Einschalten
admin-go-disable = Ausschalten
admin-title-start = { $name } starten?
admin-title-stop = { $name } beenden?
admin-title-restart = { $name } neu starten?
admin-title-enable = { $name } mit Windows starten?
admin-title-disable = { $name } nicht mehr mit Windows starten?
admin-text-start = Windows startet auch die Dienste, die er braucht.
admin-text-stop = Programme, die ihn nutzen, funktionieren vielleicht nicht, bis er wieder läuft.
admin-text-restart = Programme, die ihn nutzen, funktionieren vielleicht kurz nicht.
admin-text-enable = Die App startet für jeden Benutzer, der sich anmeldet.
admin-text-disable = Die App startet nicht mehr, wenn sich ein Benutzer anmeldet. Sie bleibt installiert.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] Ein weiterer Dienst startet mit ihm: { $names }.
   *[other] { $count } weitere Dienste starten mit ihm: { $names }.
}
admin-also-stop = { $count ->
    [one] Ein Dienst braucht ihn und wird zuerst beendet: { $names }.
   *[other] { $count } Dienste brauchen ihn und werden zuerst beendet: { $names }.
}
admin-also-restart = { $count ->
    [one] Ein Dienst braucht ihn. Er wird zuerst beendet und danach wieder gestartet: { $names }.
   *[other] { $count } Dienste brauchen ihn. Sie werden zuerst beendet und danach wieder gestartet: { $names }.
}
admin-names-more = { $names } und { $count } weitere
admin-asking = Der Tasklumen-Dienst wird gefragt…
admin-approving = Es wird gewartet, bis ein Administrator die Frage von Windows beantwortet…
admin-acting-start = { $name } wird gestartet…
admin-acting-stop = { $name } wird beendet…
admin-acting-restart = { $name } wird neu gestartet…
admin-acting-enable = { $name } wird eingeschaltet…
admin-acting-disable = { $name } wird ausgeschaltet…
admin-done-start = { $name } wurde gestartet.
admin-done-stop = { $name } wurde beendet.
admin-done-restart = { $name } wurde neu gestartet.
admin-done-enable = { $name } startet wieder mit Windows.
admin-done-disable = { $name } startet nicht mehr mit Windows.
admin-done-start-more = { $count ->
    [one] { $name } und ein weiterer Dienst wurden gestartet.
   *[other] { $name } und { $count } weitere Dienste wurden gestartet.
}
admin-done-stop-more = { $count ->
    [one] { $name } und ein Dienst, der ihn braucht, wurden beendet.
   *[other] { $name } und { $count } Dienste, die ihn brauchen, wurden beendet.
}
admin-done-restart-more = { $count ->
    [one] { $name } und ein Dienst, der ihn braucht, wurden neu gestartet.
   *[other] { $name } und { $count } Dienste, die ihn brauchen, wurden neu gestartet.
}
# { $why } is one of the reasons below.
admin-not-start = { $name } wurde nicht gestartet. { $why }
admin-not-stop = { $name } wurde nicht beendet. { $why }
admin-not-restart = { $name } wurde nicht neu gestartet. { $why }
admin-not-enable = { $name } wurde nicht eingeschaltet. { $why }
admin-not-disable = { $name } wurde nicht ausgeschaltet. { $why }
admin-why-error = Windows hat mit dem Fehler { $code } geantwortet.
admin-why-slow = Es wurde nicht innerhalb von 30 Sekunden fertig.
admin-why-critical = Ohne ihn funktioniert Windows nicht mehr.
admin-why-protected = Windows schützt ihn.
admin-why-core = Er ist ein Kernbestandteil von Windows.
admin-why-security = Er schützt diesen PC. Sein eigenes Programm kann ihn ausschalten.
admin-why-self = Er gehört zu Tasklumen.
admin-why-hosts = In seinem Prozess laufen andere Dienste.
admin-why-too-many = Zu viele Dienste brauchen ihn.
admin-why-gone = Es gibt ihn nicht mehr.
admin-why-changed = Inzwischen hat sich etwas geändert. Sehen Sie sich die Liste an und versuchen Sie es erneut.
admin-why-acl = Windows lässt es nicht zu, auch nicht für einen Administrator.
admin-why-unchecked = Tasklumen konnte es nicht prüfen und lässt es daher unverändert.
admin-refused = Tasklumen lässt { $name } unverändert. { $why }
admin-not-approved = Nichts wurde geändert: Kein Administrator hat zugestimmt.
admin-missing-installed = Das braucht einen Administrator über den Tasklumen-Dienst, den dieser PC nicht hat.
admin-missing-copy = Das braucht einen Administrator, und nur die von Setup installierte Kopie von Tasklumen kann darum bitten. Diese Kopie kann es nicht.
admin-no-answer = Der Tasklumen-Dienst hat nicht geantwortet. Nichts wurde geändert.
admin-grant-ended = Die Zustimmung des Administrators ist abgelaufen. Nichts wurde geändert.
admin-expired = Die Frage war länger als eine Minute offen. Nichts wurde geändert.
admin-lost = Die Verbindung zum Tasklumen-Dienst ist während der Arbeit abgebrochen. Die Liste zeigt, was jetzt läuft.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = Administrator
admin-give-up = Abgeben
admin-shield-tip = Tasklumen darf als Administrator handeln, bis es beendet wird. „Abgeben“ beendet das jetzt.
admin-tray = Darf als Administrator handeln, bis es beendet wird

startup-title = { $count ->
    [0] Keine App startet mit Windows.
    [one] Eine App startet mit Windows.
   *[other] { $count } Apps starten mit Windows.
}
startup-count = { $count ->
    [one] { $count } Eintrag
   *[other] { $count } Einträge
}
startup-reading = Die Apps, die mit Windows starten, werden gelesen…
startup-failed = Die Apps, die mit Windows starten, können nicht gelesen werden.
startup-nothing = Keine App startet mit Windows.
startup-on = Mit Windows starten
startup-off = Nicht starten
startup-starts-with = { $app } startet mit Windows
startup-asks = Windows fragt vorher um Erlaubnis
startup-name = Name
startup-impact = Bremst den Start
startup-publisher = Herausgeber
startup-starts = Startet
startup-high = Hoch
startup-medium = Mittel
startup-low = Niedrig
startup-is-on = An
startup-is-off = Aus
startup-task = Geplante Aufgabe
startup-package = App aus dem Store
startup-admin = Nur ein Administrator kann diese umschalten, und Tasklumen kann noch nicht darum bitten.
startup-in-settings = Apps aus dem Store werden in den Windows-Einstellungen unter Apps, Autostart umgeschaltet.
startup-is-task = Eine geplante Aufgabe wird in der Aufgabenplanung umgeschaltet.
startup-unknown = Windows hat nicht gesagt, ob diese eingeschaltet ist.
startup-gone = { $app } steht nicht mehr in der Liste von Windows. Öffnen Sie die Seite erneut, um die neue Liste zu sehen.
startup-refused = { $app } konnte nicht umgeschaltet werden. Windows lässt das nicht zu.
startup-no-impact = Wie sehr sie den Start bremst, ist nicht bekannt.
startup-no-publisher = Der Herausgeber ist nicht bekannt.
users-title-you = { $name } nutzt { $size } Arbeitsspeicher in { $count ->
    [one] einem Prozess
   *[other] { $count } Prozessen
}.
users-title-away = { $name } ist angemeldet, aber abwesend, und nutzt { $size } Arbeitsspeicher.
users-title-other = { $name } ist auch angemeldet und nutzt { $size } Arbeitsspeicher.
users-title-windows = Windows und Dienste nutzen { $size } Arbeitsspeicher in { $count ->
    [one] einem Prozess
   *[other] { $count } Prozessen
}.
users-title-alone = Nur Sie sind an diesem PC angemeldet.
users-session = Sitzung { $id }
users-you = Sie
users-disconnected = Getrennt
users-windows = Windows und Dienste
users-more = { $count ->
    [one] ein weiterer Prozess
   *[other] { $count } weitere Prozesse
}
users-name = Name
users-signed-in = Angemeldet
users-cpu = Prozessor
users-memory = Arbeitsspeicher
users-disk = Datenträger
users-network = Netzwerk
users-disconnect = Trennen
users-sign-out = Abmelden
users-later = Trennen und Abmelden kommen mit einer späteren Version.
users-no-signin = Die Anmeldezeit kann nicht gelesen werden.
users-no-cpu = Die Nutzung des Prozessors kann nicht gelesen werden.
users-no-disk = Die Nutzung des Datenträgers kann nicht gelesen werden.
users-no-net = Die Nutzung des Netzwerks kann nicht gelesen werden.
details-title = { $name }, PID { $pid }, nutzt { $size } Arbeitsspeicher.
details-title-all = { $count } Prozesse nutzen { $size } Arbeitsspeicher.
details-none = Kein Prozess passt zu „{ $filter }“.
details-name = Name
details-pid = PID
details-status = Status
details-user = Benutzer
details-cpu = Prozessor
details-memory = Arbeitsspeicher, MB
details-cpu-time = Prozessorzeit
details-running = Wird ausgeführt
details-suspended = Angehalten
details-not-responding = Reagiert nicht
details-efficiency = Effizienzmodus
details-no-user = Der Benutzer kann nicht gelesen werden.
details-no-cpu = Die Nutzung des Prozessors kann nicht gelesen werden.
value-of = { $value } von { $total }
value-per-second = { $count } pro Sekunde
value-active = zu { $pct } ausgelastet
value-uptime = { $days } Tage { $hours } Std.

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = Die Datei der Einstellungen kann nicht gelesen werden. Deshalb wird nichts aufgezeichnet, und hier lässt sich nichts ändern. Tasklumen versucht es noch einige Sekunden und dann wieder beim nächsten Start.
settings-damaged = Die Datei der Einstellungen war beschädigt, deshalb gelten wieder die Standardwerte. Auch die Liste der Apps, die nicht aufgezeichnet werden, ist leer.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = Verlauf
settings-keep = Einen Verlauf auf diesem PC führen
settings-keep-text = Namen von Apps und was sie genutzt haben. Keine Fenstertitel und keine Dateinamen. Nichts wird gesendet.
settings-keep-for = Aufbewahren für
# $size: the size of the file, with its unit.
settings-keep-for-text = Die Datei ist jetzt { $size } groß. Sie ist nicht verschlüsselt: Programme, die in Ihrem Konto laufen, können sie lesen.
settings-keep-for-no-size = Sie ist nicht verschlüsselt: Programme, die in Ihrem Konto laufen, können sie lesen.
settings-days = { $days ->
    [one] { $days } Tag
   *[other] { $days } Tage
}
settings-pause = Verlauf anhalten
settings-pause-text = Bis dahin wird nichts aufgezeichnet. Der Rückblick zeigt eine Lücke.
settings-pause-hour = 1 Stunde
settings-pause-tomorrow = Bis morgen
# { $time } is a time of day, such as 15:32.
settings-paused = Der Verlauf ist bis { $time } angehalten
settings-paused-tomorrow = Der Verlauf ist bis morgen angehalten
settings-go-on = Fortsetzen
settings-not-recorded = Apps, die nicht aufgezeichnet werden
settings-not-recorded-none = Keine. Was eine solche App nutzt, geht nur in die Summe aller anderen Apps ein, auch was sie vorher genutzt hat.
settings-not-recorded-text = Was sie nutzen, geht nur in die Summe aller anderen Apps ein. Ihre Namen stehen nur in der Datei der Einstellungen.
settings-not-recorded-add = App hinzufügen
settings-not-recorded-again = Wieder aufzeichnen
settings-not-recorded-choose = Die Apps der letzten 30 Tage
settings-not-recorded-reading = Die Apps werden gelesen…
settings-not-recorded-nothing = In den letzten 30 Tagen wurde keine App aufgezeichnet.
# { $app } is the name of the app.
ask-not-record = { $app } nicht mehr aufzeichnen?
ask-not-record-text = Was die App bisher genutzt hat, geht in die Summe aller anderen Apps ein und kann nicht mehr einzeln gezeigt werden, und was Tasklumen über sie herausgefunden hat, wird gelöscht. Ihr Name bleibt nur in den Einstellungen.
ask-not-record-button = Nicht mehr aufzeichnen
settings-copy = Eine Kopie speichern
settings-copy-text = Eine Datei für eine Tabelle oder ein Programm. Sie kommt nur dorthin, wo Sie sie speichern.
settings-copy-button = Speichern
settings-copy-saving = Die Kopie wird gespeichert…
# { $file } is the name of the file, without its folder.
settings-copy-saved = Gespeichert als { $file }.
settings-copy-saved-table = Gespeichert als { $file }. Ein Name, der auf .json endet, speichert alles, für ein Programm.
settings-copy-empty = Es wurde noch nichts aufgezeichnet.
# { $why } is what Windows said.
settings-copy-failed = Die Kopie wurde nicht gespeichert: { $why }
settings-delete = Verlauf löschen
settings-delete-text = Ein gelöschter Verlauf kann nicht wiederhergestellt werden.
settings-delete-off = Solange der Verlauf aus ist, gibt es keinen.
settings-deleting = Das Löschen wird noch abgeschlossen.
settings-deleted = Verlauf gelöscht.
settings-last-hour = Letzte Stunde
settings-last-day = Letzter Tag
settings-delete-all = Alles löschen
settings-cancel = Abbrechen

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = Den ganzen Verlauf löschen?
ask-delete-all-text = { $days ->
    [one] Der Verlauf des letzten Tages wird von diesem PC entfernt. Er kann nicht wiederhergestellt werden. Ihre Einstellungen bleiben.
   *[other] Der Verlauf der letzten { $days } Tage wird von diesem PC entfernt. Er kann nicht wiederhergestellt werden. Ihre Einstellungen bleiben.
}
ask-delete-hour = Den Verlauf der letzten Stunde löschen?
ask-delete-day = Den Verlauf der letzten 24 Stunden löschen?
ask-delete-part-text = „App-Verlauf“ zählt ganze Tage zusammen. Deshalb wird dort jeder Tag, den dieser Zeitraum berührt, vollständig gelöscht. Ein gelöschter Verlauf kann nicht wiederhergestellt werden. Ihre Einstellungen bleiben.
ask-delete-button = Löschen
ask-turn-off = Den Verlauf ausschalten?
ask-turn-off-text = { $days ->
    [one] Der Verlauf des letzten Tages wird von diesem PC entfernt, und ab jetzt wird nichts mehr aufbewahrt. Er kann nicht wiederhergestellt werden.
   *[other] Der Verlauf der letzten { $days } Tage wird von diesem PC entfernt, und ab jetzt wird nichts mehr aufbewahrt. Er kann nicht wiederhergestellt werden.
}
ask-turn-off-button = Ausschalten

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = Fenster
settings-speed = Aktualisierungsgeschwindigkeit
speed-high = Hoch
speed-normal = Normal
speed-low = Niedrig
speed-paused = Angehalten
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = Die Zahlen ändern sich zweimal pro Sekunde. Braucht mehr vom Prozessor.
settings-speed-normal = Die Zahlen ändern sich jede Sekunde.
settings-speed-low = Die Zahlen ändern sich alle 4 Sekunden. F5 misst sofort.
settings-speed-paused = Die Zahlen stehen still. F5 misst einmal.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = Angehalten um { $time }
speed-go-on = Fortsetzen
early-paused = Vorläufiges Ergebnis. F5 misst erneut.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = Aufnahme: { $count } von 60 Sekunden
minute-runs-short = { $count } von 60 s
minute-ready = Aufgezeichnet: { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}
minute-ready-short = Aufgezeichnet
minute-saving = Die Aufnahme wird gespeichert…
minute-saving-short = Speichern…
minute-saved = Gespeichert als { $file }
minute-saved-short = Gespeichert
# { $why } is what Windows says.
minute-failed = Die Aufnahme wurde nicht gespeichert: { $why }
minute-failed-short = Nicht gespeichert
minute-stop = Beenden
minute-save = Speichern
minute-save-it = Aufnahme speichern
minute-discard = Aufnahme verwerfen
minute-close = Schließen
minute-note-runs = Aufnahme, { $count } von 60 Sekunden. Nutzen Sie den PC so, wie wenn er sich langsam anfühlt, und lassen Sie dieses Fenster offen.
minute-note-ready = Sie ist nur in diesem Fenster, bis Sie sie speichern. In der Datei heißen Ihre Apps App-A, App-B und so weiter.
minute-note-saved = Gespeichert als { $file }. Sehen Sie sie sich an, bevor Sie sie jemandem geben.

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = Infobereich
settings-start = Mit Windows starten
settings-start-text = Bei der Anmeldung kommt nur das Symbol im Infobereich, ohne Fenster.
settings-start-refused = Windows hat die Änderung nicht zugelassen, daher ist es wie vorher.
settings-stay = Im Infobereich bleiben, wenn das Fenster geschlossen wird
settings-stay-text = Das Symbol zeigt, wie ausgelastet der Prozessor ist, und leuchtet auf, wenn Tasklumen findet, was den PC bremst.
settings-stay-on = Das Symbol zeigt, wie ausgelastet der Prozessor ist, und leuchtet auf, wenn Tasklumen findet, was den PC bremst. Strg+Alt+Esc öffnet das Fenster.
settings-stay-taken = Das Symbol zeigt, wie ausgelastet der Prozessor ist, und leuchtet auf, wenn Tasklumen findet, was den PC bremst. Ein anderes Programm nutzt Strg+Alt+Esc, daher öffnet nur ein Klick auf das Symbol das Fenster.
settings-widget = Schwebendes Widget
settings-widget-off = Ein kleines Fenster, das im Vordergrund bleibt und sagt, was den PC bremst.
settings-widget-on = Es bleibt im Vordergrund. Ziehen Sie es, wohin Sie möchten; ein Klick öffnet Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = KI-Assistenten
settings-assistants-now = KI-Assistenten Tasklumen fragen lassen
settings-assistants-now-text = Ein Assistent, den Sie mit „tl mcp“ verbinden, kann dann die Namen Ihrer Apps lesen und was sie nutzen. Er kann nichts ändern. Die meisten Assistenten senden, was sie lesen, an ihren Hersteller.
settings-assistants-history = Auch den Verlauf
settings-assistants-history-text = Was diesen PC früher gebremst hat, und welche Apps damals am meisten genutzt haben.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. "Ctrl+Alt+Esc" and "Settings > Apps" are the German names.
settings-task-manager = Task-Manager
settings-instead = Stattdessen Tasklumen öffnen
settings-instead-off = Oft genügt Strg+Alt+Esc, und das ändert nichts an Windows.
settings-instead-on = Strg+Umschalt+Esc und das Menü der Taskleiste öffnen Tasklumen anstelle des Windows-Task-Managers.
settings-instead-other = Jetzt öffnet sich { $tool } anstelle des Windows-Task-Managers.
settings-instead-removed = Der Windows-Task-Manager öffnet sich wieder, weil etwas die Änderung entfernt hat. Sicherheitsprogramme tun das oft. Strg+Alt+Esc braucht keine Änderung.
settings-instead-portable = Das braucht die installierte Version.
settings-instead-running = Setup ändert es. Windows fragt zuerst nach einem Administrator.
settings-instead-unchanged = Nichts wurde geändert.
settings-instead-safe-mode = Nichts wurde geändert. Windows ist im abgesicherten Modus.
settings-instead-unusual-path = Nichts wurde geändert. Der Pfad des Ordners für Programme hat Zeichen, die eine geplante Aufgabe von Windows nicht verwenden kann.
settings-instead-path-filter = Nichts wurde geändert. Ein anderes Werkzeug hat geändert, wie Windows seinen Task-Manager startet.
settings-instead-policy = Nichts wurde geändert. Ihre Organisation erlaubt nicht, einen Task-Manager zu öffnen.
settings-instead-app-locker = Nichts wurde geändert. Dieser PC hat Regeln dafür, welche Programme laufen dürfen. Sie könnten Tasklumen jederzeit sperren, und dann würde sich kein Task-Manager öffnen.
settings-instead-blocked = Nichts wurde geändert. Tasklumen kann auf diesem PC nicht anstelle des Windows-Task-Managers starten. Vielleicht sperrt es ein Sicherheitsprogramm oder eine Regel Ihrer Organisation.
settings-own = Windows-Task-Manager
settings-own-text = Öffnet den Task-Manager von Windows, auch wenn sich Tasklumen an seiner Stelle öffnet.
settings-own-open = Öffnen
instead-ask = Tasklumen anstelle des Windows-Task-Managers öffnen?
instead-ask-other = Jetzt öffnet sich { $tool } an seiner Stelle. Tasklumen übernimmt, und wenn Sie das ausschalten, kommt { $tool } zurück, sofern es noch da ist.
instead-ask-shortcut = Strg+Alt+Esc öffnet Tasklumen, ohne etwas an Windows zu ändern, solange Tasklumen im Infobereich bleibt. Wenn Ihnen das genügt, hören Sie hier auf.
instead-ask-change = Wenn Sie das einschalten, startet Windows Tasklumen anstelle seines eigenen Task-Managers. Dafür setzt Setup einen Wert in der Registrierung und fügt zwei geplante Aufgaben hinzu, die den Windows-Task-Manager zurückbringen, falls Tasklumen beschädigt ist. Der Windows-Task-Manager selbst wird nicht geändert.
instead-ask-security = Manche Sicherheitsprogramme wie Kaspersky und Malwarebytes melden oder entfernen diesen Wert, weil auch Schadsoftware ihn nutzt. Sie können das hier jederzeit ausschalten. Ohne Tasklumen entfernen Sie Tasklumen unter Einstellungen > Apps, oder geben Sie das in einem Terminal ein, das als Administrator läuft: { $command }
instead-ask-go = Einschalten

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = Updates
settings-updates-check = Einmal am Tag nach einer neuen Version suchen
settings-updates-not-asked = Tasklumen fragt nichts, bis Sie das einschalten. Dann fragt es GitHub, das Ihre IP-Adresse sieht, wie bei jedem Download.
settings-updates-off = Tasklumen fragt nichts. Setup von der Seite der Versionen installiert eine neuere Version.
settings-updates-on = Tasklumen fragt GitHub einmal am Tag, das Ihre IP-Adresse sieht, wie bei jedem Download.
settings-updates-no-keys = Diese Version hat noch keine Schlüssel, um eine neue zu prüfen, daher fragt sie nichts. Setup von der Seite der Versionen installiert eine neuere Version.
settings-updates-asking = GitHub wird nach der neuesten Version gefragt.
settings-updates-newest = Das ist die neueste Version.
settings-updates-newer = Version { $version } ist erschienen. Ihr Setup auf der Seite der Versionen installiert sie über diese.
settings-updates-scoop = Version { $version } ist erschienen. Scoop aktualisiert diese Kopie: scoop update tasklumen
settings-updates-unverified = Die Angaben zum Update konnten nicht geprüft werden, daher wurde nichts davon behalten.
settings-updates-unconfirmed = Es ließ sich nicht bestätigen, dass dies die neueste Version ist.
settings-updates-unpublished = Auf GitHub gibt es gerade keine Angaben zu Updates. Tasklumen fragt später erneut.
settings-updates-unreachable = GitHub war nicht erreichbar. Tasklumen fragt später erneut.
settings-updates-now = Jetzt suchen
settings-updates-here = Version { $version } ist erschienen, und diese Kopie kann sie installieren.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = Version { $version }
settings-update-ready = „Installieren“ lädt sie von GitHub herunter, und Setup setzt sie nach der Zustimmung von Windows ein. Tasklumen schließt sich kurz und öffnet sich wieder.
settings-update-ready-app = „Installieren“ lädt sie von GitHub herunter und setzt sie an die Stelle dieser Kopie. Tasklumen schließt sich kurz und öffnet sich mit der neuen Version wieder.
settings-update-downloading = Download: { $percent } % sind da.
settings-update-setup = Setup installiert sie. Windows fragt zuerst nach einem Administrator, und das Fenster von Setup zeigt den Rest.
settings-update-exchanging = Die neuen Dateien treten an die Stelle der alten, und die neue Version startet. Ihr Fenster kommt an die Stelle von diesem.
settings-update-download-failed = Der Download wurde nicht fertig, und nichts wurde geändert. „Installieren“ versucht es erneut.
settings-update-damaged = Der Download passte nicht zur Version, auch beim zweiten Mal, daher wurde er gelöscht und nichts wurde geändert.
settings-update-no-setup = Das Setup dieser Kopie fehlt oder startet nicht. Setup von der Seite der Versionen repariert Tasklumen und installiert die neue Version.
settings-update-not-installed = Setup hat sie nicht installiert, und nichts wurde geändert: Sein Fenster hat gesagt, warum, oder niemand hat in Windows zugestimmt.
settings-update-not-exchanged = Die neuen Dateien konnten nicht an die Stelle der alten treten, und nichts wurde geändert: Der Ordner ist vielleicht schreibgeschützt, der Datenträger voll oder eine Datei in Verwendung. Die Seite der Versionen hat die neue Version auch.
settings-update-not-proven = Die neue Version hat ihre Daten hier nicht rechtzeitig gezeigt, daher wurden ihre Dateien wieder entfernt, und diese Version ist zurück. Sonst wurde nichts geändert.
settings-update-install = Installieren
settings-update-cancel = Abbrechen
settings-releases = Versionen
settings-releases-text = Jede Version von Tasklumen mit ihrem Setup und dem, was sich geändert hat, auf GitHub.
settings-releases-open = Öffnen
settings-crashes = Absturzberichte
settings-crashes-send = Nach einem Absturz einen Bericht senden
settings-crashes-no-server = Diese Version hat noch keine Adresse für Absturzberichte. Sie schreibt, fragt und sendet nichts.
settings-crashes-never-text = Es wird nichts gesendet. Was ein Absturz auf diesem PC hinterlassen hat, wird beim nächsten Start gelöscht.
settings-crashes-ask-text = Nach einem Absturz zeigt der nächste Start den ganzen Bericht und sendet ihn nur, wenn Sie zustimmen.
settings-crashes-always-text = Nach einem Absturz sendet der nächste Start den Bericht ohne Frage: die Version von Tasklumen, die Version von Windows und die Stelle im Code.
settings-crashes-sending = Der Bericht wird gesendet…
settings-crashes-sent = Der Bericht wurde gesendet.
settings-crashes-not-sent = Der Bericht konnte nicht gesendet werden. Er bleibt bis zum nächsten Start auf diesem PC.
settings-crashes-refused = Der Server hat den Bericht nicht angenommen, deshalb wurde er gelöscht.
settings-crashes-never = Nie
settings-crashes-ask = Jedes Mal fragen
settings-crashes-always = Immer
crash-ask = Tasklumen wurde unerwartet beendet. Bericht senden?
crash-ask-text = Das ist der ganze Bericht. Er geht an Solvaris, den Hersteller von Tasklumen, und enthält keine Namen Ihrer Apps, Ihrer Dateien oder von Personen.
crash-ask-send = Senden
crash-ask-delete = Nicht senden
widget-off = Aus
widget-small = Klein
widget-medium = Mittel
widget-large = Groß
widget-hide = Widget ausblenden
ask-stay = Tasklumen im Infobereich behalten?
ask-stay-text = Sein Symbol zeigt, wie ausgelastet der Prozessor ist, und leuchtet auf, wenn Tasklumen findet, was den PC bremst. Ein Klick darauf oder Strg+Alt+Esc öffnet dieses Fenster wieder. Sie können das in den Einstellungen ändern.
ask-stay-text-taken = Sein Symbol zeigt, wie ausgelastet der Prozessor ist, und leuchtet auf, wenn Tasklumen findet, was den PC bremst. Ein Klick darauf öffnet dieses Fenster wieder. Sie können das in den Einstellungen ändern.
ask-stay-button = Im Infobereich behalten
ask-stay-quit = Beenden

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Tasklumen öffnen
tray-windows = Windows-Task-Manager öffnen
tray-give-up-admin = Administratorzugriff abgeben
tray-quit = Beenden
tray-no-window = Das Fenster konnte nicht geöffnet werden. Stattdessen öffnet sich der Windows-Task-Manager.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = Heute
history-clear = Verlauf löschen
history-name = Name
history-apps = { $count ->
    [one] { $count } App
   *[other] { $count } Apps
}
history-cpu = Prozessorzeit, ungefähr
history-io = Gelesen und geschrieben
history-net = Netzwerk
history-more = { $count ->
    [0] Andere Apps und Teile von Windows
    [one] { $count } weitere App oder ein Teil von Windows
   *[other] { $count } weitere Apps und Teile von Windows
}
history-no-net = Die Nutzung des Netzwerks kann nicht gelesen werden. Dafür braucht es den Tasklumen-Dienst, der nicht lief, während diese App genutzt wurde.
history-net-part = Die Nutzung des Netzwerks wurde nur gemessen, während der Tasklumen-Dienst lief.
history-nothing = { $days ->
    [1] Für heute wurde noch nichts aufgezeichnet.
   *[other] Für die letzten { $days } Tage wurde noch nichts aufgezeichnet.
}
history-off = Solange der Verlauf aus ist, gibt es keinen. Er lässt sich in den Einstellungen einschalten.
history-since = Auf diesem PC aufgezeichnet seit { $day }. { $month ->
    [1] Januar
    [2] Februar
    [3] März
    [4] April
    [5] Mai
    [6] Juni
    [7] Juli
    [8] August
    [9] September
    [10] Oktober
    [11] November
   *[12] Dezember
}. Was davor war, ist nicht bekannt.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] In der letzten Stunde hat nichts Ihren PC gebremst.
    [one] In der letzten Stunde hat etwas Ihren PC <b>einmal</b> gebremst.
   *[other] In der letzten Stunde hat etwas Ihren PC <b>{ $count }-mal</b> gebremst.
}
look-title-day = { $count ->
    [0] In den letzten 24 Stunden hat nichts Ihren PC gebremst.
    [one] In den letzten 24 Stunden hat etwas Ihren PC <b>einmal</b> gebremst.
   *[other] In den letzten 24 Stunden hat etwas Ihren PC <b>{ $count }-mal</b> gebremst.
}
look-title-week = { $count ->
    [0] In den letzten 7 Tagen hat nichts Ihren PC gebremst.
    [one] In den letzten 7 Tagen hat etwas Ihren PC <b>einmal</b> gebremst.
   *[other] In den letzten 7 Tagen hat etwas Ihren PC <b>{ $count }-mal</b> gebremst.
}
look-title-month = { $count ->
    [0] In den letzten 30 Tagen hat nichts Ihren PC gebremst.
    [one] In den letzten 30 Tagen hat etwas Ihren PC <b>einmal</b> gebremst.
   *[other] In den letzten 30 Tagen hat etwas Ihren PC <b>{ $count }-mal</b> gebremst.
}
look-off = Der Rückblick braucht den Verlauf.
look-open-settings = Einstellungen öffnen
look-back = Zurück
look-yesterday = Gestern
look-at-yesterday = Gestern um { $time }
look-date = { $day }. { $month ->
    [1] Januar
    [2] Februar
    [3] März
    [4] April
    [5] Mai
    [6] Juni
    [7] Juli
    [8] August
    [9] September
    [10] Oktober
    [11] November
   *[12] Dezember
}
look-seconds = { $seconds } s
look-minutes = { $minutes } Min.
look-hours = { $minutes ->
    [0] { $hours } Std.
   *[other] { $hours } Std. { $minutes } Min.
}
look-gap-times = { $from } bis { $to }
look-gap-off = Der PC war aus
look-gap-asleep = Der PC war im Energiesparmodus
look-gap-paused = Der Verlauf war angehalten
look-gap-not-running = Tasklumen lief nicht
look-gap-unknown = Hier wurde nichts gemessen
look-said = Was Tasklumen um { $time } gesagt hat
look-when = Von { $from } bis { $to }, { $length }.
look-show-app = { $app } in Prozesse zeigen
look-app-gone = { $app } läuft gerade nicht.
look-open = Rückblick
look-range-off = So lange wird der Verlauf nicht aufbewahrt.
look-list = Was den PC gebremst hat
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] Nichts lag über der Linie.
    [one] Einmal über der Linie.
   *[other] { $count }-mal über der Linie.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = Hat im Schnitt am meisten vom Prozessor genutzt
past-memory = Hat im Schnitt am meisten Arbeitsspeicher genutzt
past-nothing = In dieser Zeit wurde nichts aufgezeichnet.
past-since = Aufgezeichnet seit: { $day } { $time }
past-until = Aufgezeichnet bis: { $day } { $time }
ps-more = { $count ->
    [one] Es gibt noch 1 weiteren. Fügen Sie --all hinzu, um ihn zu sehen.
   *[other] Es gibt noch { $count } weitere. Fügen Sie --all hinzu, um sie zu sehen.
}

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = Design
theme-windows = Wie Windows
theme-light = Hell
theme-dark = Dunkel
theme-accent = Die Akzentfarbe von Windows verwenden
theme-contrast = Ein Kontrastdesign von Windows ist an. Es wird statt dieser Auswahl verwendet.
theme-replaced = { $count ->
    [one] { $count } Farbe wurde ersetzt, weil sie schwer zu lesen war: { $names }
   *[other] { $count } Farben wurden ersetzt, weil sie schwer zu lesen waren: { $names }
}
theme-refused = Diese Datei ist kein Tasklumen-Design.

## For the screen reader only

a11y-head = { $head }. { $text }
a11y-percent = { $value } Prozent
a11y-kilobytes = { $value } Kilobyte
a11y-megabytes = { $value } Megabyte
a11y-gigabytes = { $value } Gigabyte
a11y-kilobits = { $value } Kilobit
a11y-megabits = { $value } Megabit
a11y-gigabits = { $value } Gigabit
a11y-per-second = { $value } pro Sekunde
a11y-hours = { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
}
a11y-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
a11y-seconds = { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}
a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, im Satz genannt
a11y-row-lit = { $name }, im Satz genannt
a11y-show-in = { $words }, in { $page } zeigen
a11y-others = Alle anderen zusammen, { $value }
a11y-free = Frei, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } von { $total }
a11y-reading-over = { $resource }, { $value }, über seiner Marke von { $limit }
a11y-series = { $title }. Jetzt { $now }, niedrigster Wert { $low }, höchster { $high }.
a11y-series-limit = { $title }. Jetzt { $now }, niedrigster Wert { $low }, höchster { $high }. Die Marke liegt bei { $limit }.
a11y-series-none = { $title }. Kein Messwert in dieser Zeit.
a11y-no-reading = kein Messwert
a11y-hour = Die letzte Stunde. { $count ->
    [0] Keine Minute lag über der Linie.
    [one] { $count } Minute lag über der Linie.
   *[other] { $count } Minuten lagen über der Linie.
}
a11y-tile = { $app }, { $value } von { $total }
a11y-missing = { $reading } kann nicht gelesen werden, { $why }
a11y-by-app = { $resource } nach App
a11y-devices = Geräte
a11y-device-lit = { $reading }, gemeldet auf der Seite „{ $page }“
a11y-adapter = { $name }, empfangen { $down }, gesendet { $up }
a11y-range = Gezeigter Zeitraum
a11y-core = Kern { $core }, jetzt { $now }, höchster Wert { $high }
a11y-core-two = Kern { $core }, erster Thread jetzt { $now }, höchster Wert { $high }, zweiter Thread jetzt { $other }, höchster Wert { $other-high }
a11y-thread = Thread { $core }, jetzt { $now }, höchster Wert { $high }
a11y-sorted-a = Sortiert nach { $column }, von A bis Z
a11y-sorted = Sortiert nach { $column }, größte zuerst
a11y-sorted-up = Sortiert nach { $column }, kleinste zuerst

## The names of groups that are parts of Windows
title-shared-host = Diensthost ({ $count } Dienste)
title-nothing-to-see = (Name ohne sichtbare Zeichen)
title-virtual-machines = Virtuelle Computer

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = App, Seite, Befehl, Datei oder Port
palette-esc = Esc
palette-find = Suchen
palette-apps = Apps und Prozesse
palette-commands = Befehle
palette-pages = Seiten
palette-history = Verlauf
palette-numbers = Zahlen
palette-services = Dienste
palette-last = Zuletzt verwendet
palette-find-path = Welche App nutzt diese Datei oder diesen Ordner?
palette-find-port = Welche App nutzt Port { $port }?
palette-ask-close = { $app } zum Schließen auffordern
palette-end = { $app } beenden…
palette-file = Dateispeicherort von { $app } öffnen
palette-ended = Beendet
palette-pause-hour = Verlauf für eine Stunde anhalten
palette-pause-tomorrow = Verlauf bis morgen anhalten
palette-save-copy = Eine Kopie des Verlaufs speichern
palette-measure = Jetzt messen
palette-pause = Zahlen anhalten
palette-go-on = Zahlen fortsetzen
# { $text } is what was typed.
palette-nothing = Nichts hier heißt „{ $text }“.
palette-what = Geben Sie den Namen einer App, einer Seite, eines Befehls oder eines Dienstes ein, einen Dateipfad oder eine Portnummer.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = Herausfinden, wer eine Datei, einen Ordner oder einen Port nutzt
find-open = Datei oder Port suchen
find-back = Zurück zu Prozesse
find-title = Welche App nutzt es?
find-field = Eine Datei, ein Ordner oder eine Portnummer
find-choose-file = Datei auswählen
find-choose-folder = Ordner auswählen
find-wrong = Das ist kein Pfad und keine Portnummer.
find-hint-file = Eine Datei oder ein Ordner
find-hint-file-what = Warum sich eine Datei nicht löschen, verschieben oder umbenennen lässt. Sie können sie auch hierher ziehen.
find-hint-port = Eine Portnummer
find-hint-port-what = Welche App auf diesem PC antwortet, zum Beispiel 5173.
find-not-kept = Tasklumen behält nicht, wonach Sie suchen.
find-looking = Apps, die es nutzen, werden gesucht…
find-looking-file = Apps, die diese Datei nutzen, werden gesucht…
find-looking-folder = Apps, die diesen Ordner nutzen, werden gesucht…
find-looking-port = Die App, die Port { $port } nutzt, wird gesucht…
find-stop = Suche beenden
find-seconds = Das dauert höchstens 3 Sekunden.
find-file = { $app } hat diese Datei geöffnet.
find-file-many = { $count ->
    [one] <b>{ $count } App</b> hat diese Datei geöffnet.
   *[other] <b>{ $count } Apps</b> haben diese Datei geöffnet.
}
find-folder = { $app } nutzt etwas in diesem Ordner.
find-folder-many = { $count ->
    [one] <b>{ $count } App</b> nutzt etwas in diesem Ordner.
   *[other] <b>{ $count } Apps</b> nutzen etwas in diesem Ordner.
}
find-port = { $app } nutzt Port { $port }.
find-port-many = { $count ->
    [one] <b>{ $count } App</b> nutzt Port { $port }.
   *[other] <b>{ $count } Apps</b> nutzen Port { $port }.
}
find-nobody-file = <b>Keine App</b> hat diese Datei geöffnet.
find-nobody-folder = <b>Keine App</b> nutzt diesen Ordner.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>Keine App</b> wurde gefunden.
find-nobody-port = <b>Keine App</b> nutzt Port { $port }.
find-nobody-port-why = Diese Seite sucht weiter, daher erscheint hier eine App, sobald sie ihn nutzt.
find-port-left = Eine App hat eine Verbindung darauf geschlossen. Windows hält den Port danach noch ein paar Minuten reserviert.
find-permissions-file = Wenn Windows sich weiter weigert, sie zu löschen oder zu verschieben, liegt es vielleicht an den Berechtigungen der Datei.
find-permissions-folder = Wenn Windows sich weiter weigert, ihn zu löschen oder zu verschieben, liegt es vielleicht an den Berechtigungen des Ordners.
find-partial = Die Liste ist vielleicht nicht vollständig.
find-partial-file = Manche Prozesse gehören zu Windows oder zu einem anderen Benutzer und konnten nicht geprüft werden.
find-partial-folder = Manche Prozesse gehören zu Windows oder zu einem anderen Benutzer und konnten nicht geprüft werden, und ein großer Ordner kann mehr als 3 Sekunden brauchen.
find-partial-stopped = Die Suche wurde vor ihrem Ende beendet.
find-only-this-pc = Nur die Apps auf diesem PC sind zu sehen, nicht die auf dem anderen Computer.
find-likely-means = „Wahrscheinlich“ heißt, dass Windows die Datei für diese App aufführt, die App aber nicht bestätigt hat, dass sie sie braucht.
find-again = Erneut prüfen
find-location = Dateispeicherort öffnen
find-location-failed = Dieser Ort konnte nicht gezeigt werden.
find-nothing-there = Unter diesem Pfad ist nichts.
find-nothing-there-why = Vielleicht wurde es verschoben, umbenannt oder gelöscht.
find-denied = Windows lässt Tasklumen das nicht ansehen.
find-denied-why = Es gehört vielleicht zu Windows oder zu einem anderen Benutzer.
find-failed = Tasklumen konnte es nicht ansehen.
find-failed-why = Windows hat den Fehler { $code } gemeldet.
find-ports-failed = Die Ports konnten nicht gelesen werden.
find-server = Dieser Pfad führt zu einem anderen Computer, <b>{ $server }</b>.
find-server-why = Um dort nachzusehen, meldet sich Windows mit Ihrem Namen bei { $server } an. Ein Server, dem Sie nicht vertrauen, könnte das missbrauchen.
find-server-not-yet = Tasklumen hat ihn nicht kontaktiert. Es sieht auch nur die Apps auf diesem PC, nicht die auf { $server }.
find-server-no = Nicht nachsehen
find-server-yes = Auf { $server } nachsehen
find-app = App
find-uses = Nutzt
find-sure = Wie sicher
find-protocol = Protokoll
find-here = Auf diesem PC
find-there = Gegenseite
find-certain = Sicher
find-likely = Wahrscheinlich
find-folder-itself = Der Ordner selbst
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } und { $count } weitere
find-more = und { $count } weitere
find-rows-more = { $count ->
    [one] { $count } weitere Verbindung wird nicht angezeigt.
   *[other] { $count } weitere Verbindungen werden nicht angezeigt.
}
find-so-far = { $count } bisher
find-entries = { $count ->
    [one] { $count } Eintrag
   *[other] { $count } Einträge
}
find-state-waiting = Wartet auf Verbindungen
find-state-connected = Verbunden
find-state-connecting = Wird verbunden
find-state-closing = Wird geschlossen
# UDP, which has no connections.
find-state-open = Offen
find-no-app = Die App kann nicht gelesen werden. Sie wurde beendet, bevor Tasklumen fragen konnte, oder sie ist gerade erst gestartet.
find-no-other-side = Es gibt noch keine Gegenseite. Die App wartet auf eine Verbindung.
find-no-other-side-udp = UDP arbeitet ohne feste Gegenseite.

## The question of the app while setup removes Tasklumen.

uninstall-ask = Auch Ihre Einstellungen und den Verlauf löschen?
uninstall-text = Sie liegen in { $folder }. Ein gelöschter Verlauf kann nicht wiederhergestellt werden. Was Sie behalten, ist beim nächsten Installieren von Tasklumen wieder da.
# A copy for one user removes itself: Windows' own buttons Ja, Nein and Abbrechen answer it.
uninstall-own-ask = Tasklumen von diesem PC entfernen?
uninstall-own-data = Ihre Einstellungen und der Verlauf liegen in { $folder }. „Ja“ löscht sie mit, und ein gelöschter Verlauf kann nicht wiederhergestellt werden. „Nein“ behält sie für das nächste Installieren von Tasklumen. „Abbrechen“ ändert nichts.
uninstall-own-running = Tasklumen wurde nicht beendet, daher wurde nichts entfernt. Den Windows-Task-Manager öffnen, um es zu beenden?
uninstall-own-in-use = Programme nutzen diese Dateien von Tasklumen: { $files }. Sonst wurde nichts entfernt. Schließen Sie diese Programme und entfernen Sie Tasklumen dann erneut.
uninstall-own-program = Tasklumen wurde entfernt, aber sein Ordner konnte nicht gelöscht werden: { $folder }. Sie können ihn selbst löschen.

## The page Now at the first start.

first-title = Eine Sache vorab
first-history = { $days ->
    [one] Der Verlauf wird { $days } Tag lang auf diesem PC aufbewahrt
   *[other] Der Verlauf wird { $days } Tage lang auf diesem PC aufbewahrt
}
first-history-text = Namen von Apps und was sie genutzt haben. Nichts wird gesendet.
first-off = Ausschalten
first-settings = Alle Einstellungen
