use super::{Language, Texts};

pub(super) static TEXTS: Texts = Texts {
    language: Language::German,
    title: "Tasklumen-Setup",

    install: "Tasklumen {version} installieren",
    update: "Tasklumen {installed} auf {version} aktualisieren",
    mend: "Tasklumen {version} prüfen und reparieren",
    about_install: "Tasklumen zeigt, was diesen PC bremst. Wenn eine Kopie läuft, die nur für Sie \
                    installiert ist, beendet Setup sie.",
    about_service: "Für alle legt Setup Tasklumen in den Ordner für Programme und fügt einen \
                    Dienst hinzu. Er läuft nur, solange Tasklumen ihn braucht, und liest, was \
                    Windows sonst niemandem zeigt.",
    about_replacement: "Der Windows-Task-Manager bleibt, wie er ist. In der Kopie für alle \
                        Benutzer wählen Sie in den Einstellungen, welcher der beiden sich mit \
                        Strg+Umschalt+Esc öffnet.",
    about_update: "Setup beendet Tasklumen, während es die Dateien austauscht. Wenn die neue \
                   Version auf diesem PC nicht funktioniert, kommt die alte zurück.",
    about_mend: "Setup vergleicht jede Datei dieser Version mit seiner eigenen Kopie und ersetzt, \
                 was beschädigt ist oder fehlt.",
    privacy: "Datenschutzerklärung",
    for_all: "Für alle auf diesem PC installieren",
    for_me: "Nur für mich installieren",
    for_me_note: "Dafür ist kein Administrator nötig. Diese Kopie sieht weniger von Windows und \
                  von anderen Benutzern.",
    start_update: "Aktualisieren",
    start_mend: "Prüfen und reparieren",
    administrator: "Windows fragt nach einem Administrator.",
    update_check: "Einmal am Tag nach einer neuen Version suchen",

    installing: "Tasklumen wird installiert",
    updating: "Tasklumen wird aktualisiert",
    mending: "Tasklumen wird geprüft",
    removing: "Tasklumen wird entfernt",
    replacing: "Eine Einstellung von Windows wird geändert",
    copying: "Dateien werden kopiert",
    service: "Der Dienst wird eingerichtet",
    launcher: "Das Programm, das Tasklumen öffnet, wird ausgetauscht",
    closing: "Tasklumen wird beendet",
    starting: "Tasklumen wird gestartet",
    finishing: "Setup wird abgeschlossen",
    going_back: "Das hat nicht funktioniert. Alles wird wieder so, wie es war.",
    taking_away: "Dateien werden entfernt",
    stay_on: "Setup ändert gerade die Dateien von Tasklumen. Das dauert einen Moment.",

    held_open: "Ein anderes Programm benutzt eine Datei von Tasklumen",
    held_open_by: "{file} ist geöffnet in {programs}. Schließen Sie das Programm und versuchen Sie \
                   es noch einmal.",
    held_open_by_unknown: "Ein Programm hat {file} geöffnet, und Windows weiß nicht, welches. \
                           Schließen Sie andere Programme und versuchen Sie es noch einmal.",
    try_again: "Noch einmal versuchen",
    stop: "Abbrechen und alles rückgängig machen",
    other_copy: "Eine andere Kopie von Tasklumen läuft",
    other_copy_text: "Sie gehört nicht zu dieser Installation. Beenden Sie sie: Klicken Sie mit \
                      der rechten Maustaste auf ihr Symbol neben der Uhr und dann auf „Beenden“.",
    is_closed: "Sie ist jetzt beendet",
    app_stays: "Tasklumen lässt sich nicht beenden",
    app_stays_text: "Warten Sie noch etwas, oder beenden Sie es im Windows-Task-Manager. Wenn Sie \
                     trotzdem fortfahren, bleiben seine Einstellungen und sein Verlauf auf diesem \
                     PC.",
    wait_longer: "Länger warten",
    open_task_manager: "Windows-Task-Manager öffnen",
    go_on: "Trotzdem fortfahren",
    older: "Eine neuere Version ist installiert",
    older_text: "Auf diesem PC ist Version {installed}, und {version} ist älter. Die ältere \
                 versteht vielleicht nicht alle Einstellungen.",
    install_older: "Die ältere Version installieren",

    installed: "Tasklumen {version} ist installiert",
    in_start_menu: "Sie finden es im Startmenü.",
    close_other_first: "Eine andere Kopie von Tasklumen läuft noch. Beenden Sie sie, bevor Sie \
                        diese über das Startmenü öffnen.",
    in_order: "Tasklumen {version} ist in Ordnung",
    in_order_text: "Alle Dateien sind richtig, und der Dienst antwortet.",
    removed: "Tasklumen wurde entfernt",
    data_stays: "Seine Einstellungen und sein Verlauf sind noch in diesem Ordner, und Sie können \
                 sie löschen: {folder}",
    later: "Dateien, die noch in Verwendung sind, verschwinden beim nächsten Start von Windows.",
    previous_is_gone: "Windows öffnet wieder seinen eigenen Task-Manager. Das Werkzeug, das sich \
                       vor Tasklumen geöffnet hat, gibt es nicht mehr: {tool}",
    other_tool_stays: "Inzwischen öffnet sich ein anderes Werkzeug anstelle des \
                       Windows-Task-Managers, und Setup hat es so gelassen: {tool}",
    for_all_already: "Tasklumen ist für alle auf diesem PC installiert",
    for_all_already_text: "Eine zweite Kopie nur für Sie würde sich nie öffnen. Verwenden Sie die \
                           im Startmenü.",

    not_installed: "Tasklumen konnte nicht installiert werden",
    not_updated: "Tasklumen konnte nicht aktualisiert werden",
    not_mended: "Tasklumen konnte nicht repariert werden",
    not_removed: "Tasklumen konnte nicht entfernt werden",
    not_replaced: "Tasklumen kann sich nicht anstelle des Windows-Task-Managers öffnen",
    not_given_back: "Der Windows-Task-Manager konnte nicht zurückgeholt werden",
    nothing_changed: "Nichts wurde geändert.",
    unfinished: "Noch ist nicht alles in Ordnung. Starten Sie Setup noch einmal, oder öffnen Sie \
                 die Einstellungen von Windows, gehen Sie zu den Apps und wählen Sie bei Tasklumen \
                 „Ändern“.",
    by_hand: "Wenn Strg+Umschalt+Esc nichts öffnet, öffnen Sie ein Terminal als Administrator und \
              führen Sie diesen Befehl aus. Danach öffnet Windows wieder seinen eigenen \
              Task-Manager:",
    misuse: "Setup weiß nicht, was es tun soll",
    misuse_text: "Starten Sie es ohne weitere Wörter nach seinem Namen.",
    show_details: "Details anzeigen",
    hide_details: "Details ausblenden",

    busy: "Setup läuft bereits. Warten Sie, bis es fertig ist, und versuchen Sie es noch einmal.",
    no_administrator: "Dafür sind die Rechte eines Administrators nötig, und Windows fragt auf \
                       diesem PC nicht danach. Melden Sie sich mit dem Konto eines Administrators \
                       an und starten Sie Setup dort.",
    windows_says: "Windows meldet: {message}",
    journal_of: "Setup {version} hat hier etwas begonnen und nicht beendet. Starten Sie diese \
                 Version von Setup noch einmal, oder eine neuere.",
    journal_of_unknown: "Ein neueres Setup hat hier etwas begonnen und nicht beendet. Laden Sie \
                         die neueste Version von Setup herunter und starten Sie sie.",
    not_ours: "Setup hat das nicht angelegt und rührt es daher nicht an: {path}",
    damaged: "Dateien von Tasklumen sind beschädigt oder fehlen. Laden Sie Setup noch einmal \
              herunter und starten Sie es.",
    blocked: "{file} kann auf diesem PC nicht laufen. Vielleicht sperrt es ein Sicherheitsprogramm \
              oder eine Regel Ihrer Organisation.",
    service_is_silent: "Der Tasklumen-Dienst antwortet nicht.",
    app_stayed: "Tasklumen konnte nicht beendet werden.",
    no_user: "Hier ist niemand angemeldet, daher kann die neue Version nicht zeigen, dass sie \
              funktioniert.",
    not_proven: "Die neue Version hat auf diesem PC nicht funktioniert.",
    package: "Das Update ist beschädigt, oder es kommt nicht von den Entwicklern von Tasklumen.",
    not_local: "Das Update muss auf einem Laufwerk dieses PCs liegen.",
    too_old: "Diese Version darf nicht mehr installiert werden. Laden Sie die neueste herunter.",
    newer_is_there: "Die neuere Version {installed} ist installiert.",
    step_failed: "Einer der Schritte hat nicht funktioniert.",
    only_installed: "Das kann nur die Kopie im Ordner für Programme.",
    only_without_administrator: "Eine Kopie nur für Sie wird ohne Administratorrechte installiert. \
                                 Starten Sie Setup auf dem normalen Weg.",
    safe_mode: "Windows ist im abgesicherten Modus.",
    unusual_path: "Der Pfad des Ordners für Programme hat Zeichen, die eine geplante Aufgabe von \
                   Windows nicht verwenden kann.",
    path_filter: "Ein anderes Werkzeug hat geändert, wie Windows seinen Task-Manager startet.",
    policy: "Ihre Organisation erlaubt nicht, einen Task-Manager zu öffnen.",
    app_locker: "Dieser PC hat Regeln dafür, welche Programme laufen dürfen. Sie könnten Tasklumen \
                 jederzeit sperren, und dann würde sich kein Task-Manager öffnen.",
    other_tool: "Dieses Werkzeug öffnet sich anstelle des Windows-Task-Managers, und Sie haben \
                 nicht zugestimmt, darauf zu verzichten: {tool}",
};
