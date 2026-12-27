### Tasklumen in French: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in French, and "vous". A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.

## Navigation and title bar

nav-now = Maintenant
nav-processes = Processus
nav-performance = Performances
nav-history = Historique des applications
nav-startup = Applications de démarrage
nav-users = Utilisateurs
nav-details = Détails
nav-services = Services
nav-settings = Paramètres
nav-fold = Afficher seulement les icônes
nav-unfold = Afficher les noms
search = Rechercher des processus
search-history = Rechercher des applications
search-startup = Rechercher des applications de démarrage
search-users = Rechercher des utilisateurs
search-services = Rechercher des services
search-settings = Rechercher dans les paramètres
search-short = Rechercher
search-clear = Effacer la recherche
window-minimize = Réduire
window-maximize = Agrandir
window-restore = Restaurer
window-close = Fermer
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = Ceci est une démo. Sur un vrai PC, une autre fenêtre s’ouvre ici.
demo-saves-nothing = la démo n’enregistre pas de fichiers.

## Resources. The same five words everywhere.

resource-processor = Processeur
resource-memory = Mémoire
resource-disk = Disque
resource-network = Réseau
resource-graphics = Graphisme

## Now

also = Aussi :
now-others = toutes les autres
now-free = libre
now-recommended = recommandé
now-now = maintenant
now-ago = il y a { $seconds } s
now-hour = La dernière heure, minute par minute
now-hour-event = { $time } { $title }, { $length }
now-asked = Demandé. { $app } attend peut-être votre réponse.
now-closed = { $app } s’est fermée.
evidence-open = Afficher ce qui a été mesuré
evidence-title = Ce qui a été mesuré
evidence-reading = Mesure
evidence-value = Valeur
evidence-limit = Limite
evidence-held = Pendant
evidence-seconds = { $count } s
evidence-minutes = { $count } min
evidence-hours = { $count } h

## The readings in this table.

evidence-processor = Processeur
evidence-interrupts = Signaux du matériel
evidence-one-part = Une partie du processeur
evidence-speed = Vitesse du processeur
evidence-free = Mémoire libre
evidence-paging = Mémoire déplacée sur le disque
evidence-taken = Mémoire, avec la partie sur le disque
evidence-grown = Croissance de sa mémoire
evidence-disk = Disque
evidence-latency = Durée de chaque demande
evidence-space = Espace libre
evidence-graphics = Carte graphique
evidence-graphics-memory = Mémoire graphique
evidence-down = Réception
evidence-up = Envoi
evidence-resent = Données renvoyées
evidence-work = Sa part du processeur
evidence-work-disk = Sa part de la lecture et écriture
evidence-opening = Applications en cours d’ouverture
evidence-hung = Ne répond pas

## The same, where Windows said it. They have no value and no limit.

evidence-offline = Pas de connexion Internet
evidence-restart = Windows attend un redémarrage
evidence-update = Windows installe des mises à jour
evidence-scan = Sécurité Windows analyse
evidence-warned = Windows a averti : mémoire faible
evidence-slowed = Windows a noté : le PC se ralentit
evidence-heat = Windows a noté : le PC est chaud

## The pictures on Now: their headings, and the words at a line.

chart-speed = Vitesse pendant la dernière minute
chart-network = Le réseau pendant la dernière minute
chart-network-loss = Données renvoyées pendant la dernière minute
chart-interrupts = Signaux du matériel pendant la dernière minute
chart-latency = Durée de chaque demande pendant la dernière minute
chart-graphics = La carte graphique pendant la dernière minute
chart-graphics-memory = Mémoire graphique
chart-memory-over = Mémoire de { $app } en { $time }
chart-space = Espace libre sur le lecteur { $drive }
line-normal-speed = Vitesse normale
line-interrupts = Trop nombreux à partir d’ici : { $limit }
line-loss = Peu fiable à partir d’ici : { $limit }
device-disk = Disque { $drive }

## One minute is recorded

now-recording = { $count } sur { $total } secondes enregistrées
now-recording-stop = Arrêter
now-recording-show = Afficher l’enregistrement
now-recording-save = Enregistrer dans un fichier

## Cooling tips, the page behind the button of throttle-heat

cooling-title = Conseils de refroidissement
cooling-surface = Posez le PC sur une surface dure et plane, pour que l’air puisse entrer.
cooling-vents = Enlevez la poussière des aérations.
cooling-fan = Vérifiez que le ventilateur tourne.
cooling-apps = Fermez les applications les plus occupées jusqu’à ce que le PC ait refroidi.

## Processes

processes-count = { $count ->
    [one] { $count } processus
   *[other] { $count } processus
}
processes-none = { $count ->
    [one] { $count } processus utilise { $size } de mémoire.
   *[other] { $count } processus utilisent { $size } de mémoire.
}
processes-selected = { $count ->
    [one] { $app } utilise { $size } de mémoire.
   *[other] { $app } utilise { $size } de mémoire dans { $count } processus.
}
processes-selected-one = { $name } (PID { $pid }) utilise { $size } de mémoire.
processes-selected-many = { $count } applications utilisent ensemble { $size } de mémoire.
processes-found = { $count ->
    [0] Rien ne correspond à « { $text } ».
    [one] { $count } processus correspond à « { $text } ».
   *[other] { $count } processus correspondent à « { $text } ».
}
processes-hits = { $hits } sur { $total }
processes-show-all = Afficher les { $count } processus
processes-ask-close = Demander la fermeture
processes-ask-close-many = Demander à { $count } applications de se fermer
processes-ask-none = Elle n’a aucune fenêtre qui puisse se fermer.
processes-ask-not = Tasklumen ne peut pas demander à cette application de se fermer.
processes-end = Fin de tâche
processes-end-many = Terminer { $count } tâches
processes-run = Exécuter une nouvelle tâche
processes-columns = Choisir les colonnes
processes-part-of-windows = Composant de Windows
processes-name = Nom
processes-group-apps = Applications
processes-group-background = Arrière-plan
processes-group-windows = Windows
processes-more = { $count } de plus, chacun sous { $size }
processes-shared = Pilotes et mémoire partagée
role-page = Page
role-extension = Extension
role-graphics = Graphisme
role-network = Réseau
role-storage = Stockage
role-audio = Son
role-video = Vidéo
role-printing = Impression
role-crash-reports = Rapports d’erreurs
role-helper = Assistant
processes-state-efficiency = Mode efficacité
processes-state-paused = En pause
processes-state-not-responding = Ne répond pas
processes-state-update = Installation d’une mise à jour

## The menu of a row, and the question before "End task"

menu-ask-close = Demander la fermeture
menu-end = Fin de tâche
menu-end-tree = Terminer la tâche et tout ce qu’elle a lancé
menu-efficiency-on = Activer le mode efficacité
menu-efficiency-off = Désactiver le mode efficacité
menu-details = Afficher les détails
menu-file = Ouvrir l’emplacement du fichier
menu-copy = Copier le nom et le PID
end-title = Terminer { $app } ?
end-title-one = Terminer { $app } (PID { $pid }) ?
end-title-many = Terminer { $count } tâches ?
end-text = Elle ne pourra pas vous proposer d’enregistrer. Le travail non enregistré est perdu.
end-text-many = Elles ne pourront pas vous proposer d’enregistrer. Le travail non enregistré est perdu.
end-text-started = Tout ce qu’elle a lancé se termine aussi : { $count } processus au total. Ils ne pourront pas vous proposer d’enregistrer. Leur travail non enregistré est perdu.
end-text-windows = C’est un composant de Windows. Windows risque de cesser de fonctionner ou de redémarrer.
end-cancel = Annuler
end-failed = Impossible de terminer { $app }. Windows ne le permet pas.
efficiency-failed = Impossible de changer le mode efficacité de { $app }. Windows ne le permet pas.
file-failed = Impossible d’afficher le fichier du programme de { $app }.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = Impossible de lire { $reading }
missing-not-sampled = Mesure en cours
missing-not-supported = Non disponible sur ce PC
missing-needs-service = Nécessite le service Tasklumen
missing-access-denied = Windows ne le permet pas
missing-source-failed = Lecture impossible
missing-paused = En pause pour économiser l’énergie
missing-partial-title = Au moins { $value }
missing-partial = { $count ->
    [one] { $count } processus ne peut pas être lu : { $reason }
   *[other] { $count } processus ne peuvent pas être lus : { $reason }
}

## Performance

range-minute = 1 minute
range-ten-minutes = 10 minutes
range-hour = 1 heure
range-day = 24 heures
range-later = Les durées plus longues viendront avec l’historique des 30 derniers jours.
performance-stat = Minimum { $low }, moyenne { $mean }, maximum { $high }
performance-busiest = Les plus occupées en ce moment
performance-show-processes = Afficher dans Processus
performance-cores = { $cores } cœurs, deux threads chacun
performance-cores-plain = { $cores } cœurs
performance-cores-fast = { $cores } cœurs rapides
performance-cores-efficient = { $cores } cœurs efficaces
performance-cores-note = Le trait au-dessus d’une colonne est la charge la plus haute de la dernière minute.
performance-nothing = Aucune mesure pendant cette période
performance-minute = { $name } pendant la dernière minute
performance-network-service = Quelle application utilise le réseau, seul le service Tasklumen peut le montrer.
performance-wifi = Afficher le nom et le signal du Wi-Fi
performance-map = Ce qui est en mémoire
performance-map-rest = { $count } de plus
performance-map-free = Libre
performance-map-shared = Pilotes, partagée
fact-speed = Vitesse
fact-base-speed = Vitesse de base
fact-processes = Processus
fact-threads = Threads
fact-handles = Handles
fact-uptime = Actif depuis
fact-cache = Cache L1, L2, L3
fact-temperature = Température
fact-available = Disponible
fact-cached = En cache
fact-committed = Validée
fact-read-back = Relue depuis le disque
fact-paged-pool = Réserve paginée
fact-non-paged-pool = Réserve non paginée
fact-slots = Emplacements utilisés
fact-answer-time = Temps de réponse
fact-free-space = Espace libre
fact-type = Type
fact-read = Lu
fact-written = Écrit
fact-in-use = Utilisée
fact-received = Reçu
fact-sent = Envoyé
fact-link-speed = Vitesse de la liaison
fact-adapter = Carte
fact-ipv4 = Adresse IPv4
fact-ipv6 = Adresse IPv6
fact-graphics-memory = Mémoire graphique
fact-fan = Ventilateur
fact-power = Alimentation

services-title = { $running } services sur { $count } sont en cours d’exécution.
services-is-running = { $name } est en cours d’exécution.
services-is-stopped = { $name } est arrêté.
services-is-starting = { $name } démarre.
services-is-stopping = { $name } s’arrête.
services-is-paused = { $name } est suspendu.
services-count = { $count ->
    [one] { $count } service
   *[other] { $count } services
}
services-name = Nom
services-what = Ce qu’il fait
services-state = État
services-starts = Démarrage
services-pid = PID
services-start = Démarrer
services-stop = Arrêter
services-restart = Redémarrer
services-reading = Lecture des services…
services-failed = Impossible de lire les services.
services-unchanged = Rien n’a été modifié sur ce PC.
services-no-pid = Pas de PID. Ce service n’est pas en cours d’exécution.
services-no-description = Pas de description. L’éditeur de ce service n’en a pas écrit.
service-running = En cours d’exécution
service-stopped = Arrêté
service-starting = Démarrage…
service-stopping = Arrêt…
service-paused = Suspendu
service-pausing = Suspension…
service-resuming = Reprise…
service-start-automatic = Automatique
service-start-delayed = Automatique, différé
service-start-manual = Si nécessaire
service-start-disabled = Désactivé

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = Demander un administrateur à Windows ?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows le demande maintenant, et une fois suffit jusqu’à ce que vous quittiez Tasklumen. Tant que l’accès administrateur dure, d’autres programmes de votre compte pourraient s’en servir via Tasklumen : rendez-le avec le bouclier de la barre de titre ou le menu de l’icône quand vous avez fini. Vous voyez ce qui change avant que quoi que ce soit change.
admin-explain-go = Demander à Windows
admin-explain-service = Démarrer et arrêter des services en nécessite un.
admin-explain-startup = Basculer une application qui démarre pour tous les utilisateurs en nécessite un.
admin-go-start = Démarrer
admin-go-stop = Arrêter
admin-go-restart = Redémarrer
admin-go-enable = Activer
admin-go-disable = Désactiver
admin-title-start = Démarrer { $name } ?
admin-title-stop = Arrêter { $name } ?
admin-title-restart = Redémarrer { $name } ?
admin-title-enable = Démarrer { $name } avec Windows ?
admin-title-disable = Ne plus démarrer { $name } avec Windows ?
admin-text-start = Windows démarre aussi les services dont il a besoin.
admin-text-stop = Les programmes qui l’utilisent risquent de ne plus fonctionner jusqu’à ce qu’il redémarre.
admin-text-restart = Les programmes qui l’utilisent risquent de ne plus fonctionner un instant.
admin-text-enable = L’application démarre pour chaque utilisateur qui ouvre une session.
admin-text-disable = L’application ne démarre plus à l’ouverture de session. Elle reste installée.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] Un autre service démarre avec lui : { $names }.
   *[other] { $count } autres services démarrent avec lui : { $names }.
}
admin-also-stop = { $count ->
    [one] Un service en a besoin et s’arrête d’abord : { $names }.
   *[other] { $count } services en ont besoin et s’arrêtent d’abord : { $names }.
}
admin-also-restart = { $count ->
    [one] Un service en a besoin. Il s’arrête d’abord et redémarre ensuite : { $names }.
   *[other] { $count } services en ont besoin. Ils s’arrêtent d’abord et redémarrent ensuite : { $names }.
}
admin-names-more = { $names } et { $count } autres
admin-asking = Interrogation du service Tasklumen…
admin-approving = En attente de la réponse d’un administrateur à la question de Windows…
admin-acting-start = Démarrage de { $name }…
admin-acting-stop = Arrêt de { $name }…
admin-acting-restart = Redémarrage de { $name }…
admin-acting-enable = Activation de { $name }…
admin-acting-disable = Désactivation de { $name }…
admin-done-start = { $name } a démarré.
admin-done-stop = { $name } s’est arrêté.
admin-done-restart = { $name } a redémarré.
admin-done-enable = { $name } démarre de nouveau avec Windows.
admin-done-disable = { $name } ne démarre plus avec Windows.
admin-done-start-more = { $count ->
    [one] { $name } et un autre service ont démarré.
   *[other] { $name } et { $count } autres services ont démarré.
}
admin-done-stop-more = { $count ->
    [one] { $name } et un service qui en a besoin se sont arrêtés.
   *[other] { $name } et { $count } services qui en ont besoin se sont arrêtés.
}
admin-done-restart-more = { $count ->
    [one] { $name } et un service qui en a besoin ont redémarré.
   *[other] { $name } et { $count } services qui en ont besoin ont redémarré.
}
# { $why } is one of the reasons below.
admin-not-start = { $name } n’a pas démarré. { $why }
admin-not-stop = { $name } ne s’est pas arrêté. { $why }
admin-not-restart = { $name } n’a pas redémarré. { $why }
admin-not-enable = { $name } n’a pas été activé. { $why }
admin-not-disable = { $name } n’a pas été désactivé. { $why }
admin-why-error = Windows a répondu par l’erreur { $code }.
admin-why-slow = Cela ne s’est pas terminé en 30 secondes.
admin-why-critical = Windows cesse de fonctionner sans lui.
admin-why-protected = Windows le protège.
admin-why-core = C’est un élément central de Windows.
admin-why-security = Il protège ce PC. Son propre programme peut le désactiver.
admin-why-self = Il fait partie de Tasklumen.
admin-why-hosts = D’autres services s’exécutent dans son processus.
admin-why-too-many = Trop de services en ont besoin.
admin-why-gone = Il n’existe plus.
admin-why-changed = Quelque chose a changé entre-temps. Regardez la liste et réessayez.
admin-why-acl = Windows ne le permet pas, même à un administrateur.
admin-why-unchecked = Tasklumen n’a pas pu le vérifier, il n’y touche donc pas.
admin-refused = Tasklumen ne touche pas à { $name }. { $why }
admin-not-approved = Rien n’a été modifié : aucun administrateur n’a approuvé.
admin-missing-installed = Cela nécessite un administrateur, via le service Tasklumen, que ce PC n’a pas.
admin-missing-copy = Cela nécessite un administrateur, et seule la copie de Tasklumen installée par le programme d’installation peut en demander un. Cette copie ne le peut pas.
admin-no-answer = Le service Tasklumen n’a pas répondu. Rien n’a été modifié.
admin-grant-ended = L’approbation de l’administrateur a pris fin. Rien n’a été modifié.
admin-expired = La question est restée ouverte plus d’une minute. Rien n’a été modifié.
admin-lost = La connexion au service Tasklumen s’est interrompue pendant le travail. La liste montre ce qui s’exécute maintenant.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = Administrateur
admin-give-up = Rendre
admin-shield-tip = Tasklumen peut agir en tant qu’administrateur jusqu’à ce qu’il quitte. « Rendre » y met fin maintenant.
admin-tray = Peut agir en tant qu’administrateur jusqu’à ce qu’il quitte

startup-title = { $count ->
    [0] Aucune application ne démarre avec Windows.
    [one] Une application démarre avec Windows.
   *[other] { $count } applications démarrent avec Windows.
}
startup-count = { $count ->
    [one] { $count } entrée
   *[other] { $count } entrées
}
startup-reading = Lecture des applications qui démarrent avec Windows…
startup-failed = Impossible de lire les applications qui démarrent avec Windows.
startup-nothing = Aucune application ne démarre avec Windows.
startup-on = Démarrer avec Windows
startup-off = Ne pas démarrer
startup-starts-with = { $app } démarre avec Windows
startup-asks = Windows demandera une autorisation
startup-name = Nom
startup-impact = Ralentit le démarrage
startup-publisher = Éditeur
startup-starts = Démarre
startup-high = Élevé
startup-medium = Moyen
startup-low = Faible
startup-is-on = Activé
startup-is-off = Désactivé
startup-task = Tâche planifiée
startup-package = Application du Store
startup-admin = Seul un administrateur peut basculer celle-ci, et Tasklumen ne peut pas encore en demander un.
startup-in-settings = Les applications du Store se basculent dans les Paramètres Windows, sous Applications, Démarrage.
startup-is-task = Une tâche planifiée se bascule dans le Planificateur de tâches.
startup-unknown = Windows n’a pas indiqué si celle-ci est activée.
startup-gone = { $app } n’est plus dans la liste de Windows. Rouvrez la page pour voir la nouvelle liste.
startup-refused = Impossible de basculer { $app }. Windows ne le permet pas.
startup-no-impact = On ne sait pas à quel point elle ralentit le démarrage.
startup-no-publisher = L’éditeur n’est pas connu.
users-title-you = { $name } utilise { $size } de mémoire dans { $count ->
    [one] un processus
   *[other] { $count } processus
}.
users-title-away = { $name } a ouvert une session mais est absent, et utilise { $size } de mémoire.
users-title-other = { $name } a aussi ouvert une session et utilise { $size } de mémoire.
users-title-windows = Windows et les services utilisent { $size } de mémoire dans { $count ->
    [one] un processus
   *[other] { $count } processus
}.
users-title-alone = Vous êtes seul à avoir ouvert une session sur ce PC.
users-session = Session { $id }
users-you = Vous
users-disconnected = Déconnecté
users-windows = Windows et services
users-more = { $count ->
    [one] un autre processus
   *[other] { $count } autres processus
}
users-name = Nom
users-signed-in = Connecté depuis
users-cpu = Processeur
users-memory = Mémoire
users-disk = Disque
users-network = Réseau
users-disconnect = Déconnecter
users-sign-out = Se déconnecter
users-later = Déconnecter et fermer la session viendront dans une version ultérieure.
users-no-signin = Impossible de lire l’heure de connexion.
users-no-cpu = Impossible de lire l’utilisation du processeur.
users-no-disk = Impossible de lire l’utilisation du disque.
users-no-net = Impossible de lire l’utilisation du réseau.
details-title = { $name }, PID { $pid }, utilise { $size } de mémoire.
details-title-all = { $count } processus utilisent { $size } de mémoire.
details-none = Aucun processus ne correspond à « { $filter } ».
details-name = Nom
details-pid = PID
details-status = Statut
details-user = Utilisateur
details-cpu = Processeur
details-memory = Mémoire, Mo
details-cpu-time = Temps processeur
details-running = En cours d’exécution
details-suspended = Suspendu
details-not-responding = Ne répond pas
details-efficiency = Mode efficacité
details-no-user = Impossible de lire l’utilisateur.
details-no-cpu = Impossible de lire l’utilisation du processeur.
value-of = { $value } sur { $total }
value-per-second = { $count } par seconde
value-active = occupé à { $pct }
value-uptime = { $days } jours { $hours } h

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = Le fichier des paramètres ne peut pas être lu. Rien n’est donc enregistré, et rien ne peut être modifié ici. Tasklumen réessaie pendant quelques secondes, puis à son prochain démarrage.
settings-damaged = Le fichier des paramètres était endommagé, Tasklumen utilise donc de nouveau les valeurs par défaut. La liste des applications non enregistrées est vide, elle aussi.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = Historique
settings-keep = Conserver un historique sur ce PC
settings-keep-text = Les noms des applications et ce qu’elles ont utilisé. Ni titres de fenêtres ni noms de fichiers. Rien n’est envoyé.
settings-keep-for = Conserver pendant
# $size: the size of the file, with its unit.
settings-keep-for-text = Le fichier fait maintenant { $size }. Il n’est pas chiffré : les programmes qui s’exécutent sous votre compte peuvent le lire.
settings-keep-for-no-size = Il n’est pas chiffré : les programmes qui s’exécutent sous votre compte peuvent le lire.
settings-days = { $days ->
    [one] { $days } jour
   *[other] { $days } jours
}
settings-pause = Suspendre l’historique
settings-pause-text = Rien n’est enregistré jusque-là. La rétrospective montre un trou.
settings-pause-hour = 1 heure
settings-pause-tomorrow = Jusqu’à demain
# { $time } is a time of day, such as 15:32.
settings-paused = L’historique est suspendu jusqu’à { $time }
settings-paused-tomorrow = L’historique est suspendu jusqu’à demain
settings-go-on = Reprendre
settings-not-recorded = Applications non enregistrées
settings-not-recorded-none = Aucune. Ce qu’utilise une telle application ne compte que dans la somme de toutes les autres, y compris ce qu’elle a utilisé avant.
settings-not-recorded-text = Ce qu’elles utilisent ne compte que dans la somme de toutes les autres applications. Leurs noms ne sont conservés que dans le fichier des paramètres.
settings-not-recorded-add = Ajouter une application
settings-not-recorded-again = Enregistrer de nouveau
settings-not-recorded-choose = Les applications des 30 derniers jours
settings-not-recorded-reading = Lecture des applications…
settings-not-recorded-nothing = Aucune application n’a été enregistrée ces 30 derniers jours.
# { $app } is the name of the app.
ask-not-record = Ne plus enregistrer { $app } ?
ask-not-record-text = Ce qu’elle a utilisé jusqu’ici passe dans la somme de toutes les autres applications et ne pourra plus être affiché à part, et ce que Tasklumen a trouvé à son sujet est supprimé. Son nom reste seulement dans les paramètres.
ask-not-record-button = Ne plus enregistrer
settings-copy = Enregistrer une copie
settings-copy-text = Un fichier pour un tableur ou un programme. Il ne va que là où vous l’enregistrez.
settings-copy-button = Enregistrer
settings-copy-saving = Enregistrement de la copie…
# { $file } is the name of the file, without its folder.
settings-copy-saved = Enregistré sous { $file }.
settings-copy-saved-table = Enregistré sous { $file }. Un nom qui se termine par .json enregistre tout, pour un programme.
settings-copy-empty = Rien n’a encore été enregistré.
# { $why } is what Windows said.
settings-copy-failed = La copie n’a pas été enregistrée : { $why }
settings-delete = Supprimer l’historique
settings-delete-text = Un historique supprimé ne peut pas être récupéré.
settings-delete-off = Il n’y a pas d’historique tant qu’il est désactivé.
settings-deleting = La suppression se termine encore.
settings-deleted = Historique supprimé.
settings-last-hour = Dernière heure
settings-last-day = Dernier jour
settings-delete-all = Tout supprimer
settings-cancel = Annuler

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = Supprimer tout l’historique ?
ask-delete-all-text = { $days ->
    [one] L’historique du dernier jour est retiré de ce PC. Il ne peut pas être récupéré. Vos paramètres restent.
   *[other] L’historique des { $days } derniers jours est retiré de ce PC. Il ne peut pas être récupéré. Vos paramètres restent.
}
ask-delete-hour = Supprimer l’historique de la dernière heure ?
ask-delete-day = Supprimer l’historique des dernières 24 heures ?
ask-delete-part-text = « Historique des applications » additionne des jours entiers : chaque jour touché par cette période y est donc supprimé en entier. Un historique supprimé ne peut pas être récupéré. Vos paramètres restent.
ask-delete-button = Supprimer
ask-turn-off = Désactiver l’historique ?
ask-turn-off-text = { $days ->
    [one] L’historique du dernier jour est retiré de ce PC, et plus rien n’est conservé à partir de maintenant. Il ne peut pas être récupéré.
   *[other] L’historique des { $days } derniers jours est retiré de ce PC, et plus rien n’est conservé à partir de maintenant. Il ne peut pas être récupéré.
}
ask-turn-off-button = Désactiver

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = Fenêtre
settings-speed = Vitesse d’actualisation
speed-high = Élevée
speed-normal = Normale
speed-low = Faible
speed-paused = En pause
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = Les chiffres changent deux fois par seconde. Utilise plus de processeur.
settings-speed-normal = Les chiffres changent chaque seconde.
settings-speed-low = Les chiffres changent toutes les 4 secondes. F5 mesure aussitôt.
settings-speed-paused = Les chiffres restent figés. F5 mesure une fois.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = En pause à { $time }
speed-go-on = Reprendre
early-paused = Résultat provisoire. F5 mesure de nouveau.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = Enregistrement : { $count } sur 60 secondes
minute-runs-short = { $count } sur 60 s
minute-ready = Enregistré : { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}
minute-ready-short = Enregistré
minute-saving = Enregistrement du fichier…
minute-saving-short = Enregistrement…
minute-saved = Enregistré sous { $file }
minute-saved-short = Enregistré
# { $why } is what Windows says.
minute-failed = L’enregistrement n’a pas été sauvegardé : { $why }
minute-failed-short = Non sauvegardé
minute-stop = Arrêter
minute-save = Enregistrer
minute-save-it = Enregistrer l’enregistrement
minute-discard = Abandonner l’enregistrement
minute-close = Fermer
minute-note-runs = Enregistrement, { $count } sur 60 secondes. Utilisez le PC comme quand il semble lent, et laissez cette fenêtre ouverte.
minute-note-ready = Il n’existe que dans cette fenêtre jusqu’à ce que vous l’enregistriez. Dans le fichier, vos applications s’appellent App-A, App-B, etc.
minute-note-saved = Enregistré sous { $file }. Jetez-y un œil avant de le donner à quelqu’un.

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = Zone de notification
settings-start = Démarrer avec Windows
settings-start-text = À l’ouverture de session, seule l’icône apparaît dans la zone de notification, sans fenêtre.
settings-start-refused = Windows n’a pas autorisé la modification, rien n’a donc changé.
settings-stay = Rester dans la zone de notification à la fermeture de la fenêtre
settings-stay-text = L’icône montre l’occupation du processeur et s’allume quand Tasklumen trouve ce qui ralentit le PC.
settings-stay-on = L’icône montre l’occupation du processeur et s’allume quand Tasklumen trouve ce qui ralentit le PC. Ctrl+Alt+Échap ouvre la fenêtre.
settings-stay-taken = L’icône montre l’occupation du processeur et s’allume quand Tasklumen trouve ce qui ralentit le PC. Un autre programme utilise Ctrl+Alt+Échap, donc seul un clic sur l’icône ouvre la fenêtre.
settings-widget = Widget flottant
settings-widget-off = Une petite fenêtre qui reste au premier plan et dit ce qui ralentit le PC.
settings-widget-on = Il reste au premier plan. Faites-le glisser où vous voulez ; un clic ouvre Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = Assistants IA
settings-assistants-now = Laisser les assistants IA interroger Tasklumen
settings-assistants-now-text = Un assistant que vous connectez avec « tl mcp » peut alors lire les noms de vos applications et ce qu’elles utilisent. Il ne peut rien modifier. La plupart des assistants envoient ce qu’ils lisent à leur éditeur.
settings-assistants-history = Aussi l’historique
settings-assistants-history-text = Ce qui a ralenti ce PC auparavant, et quelles applications ont le plus utilisé à ce moment-là.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. Shortcut keys are the French names.
settings-task-manager = Gestionnaire des tâches
settings-instead = Ouvrir Tasklumen à la place
settings-instead-off = Souvent, Ctrl+Alt+Échap suffit, et cela ne change rien dans Windows.
settings-instead-on = Ctrl+Maj+Échap et le menu de la barre des tâches ouvrent Tasklumen à la place du Gestionnaire des tâches de Windows.
settings-instead-other = Maintenant, { $tool } s’ouvre à la place du Gestionnaire des tâches de Windows.
settings-instead-removed = Le Gestionnaire des tâches de Windows s’ouvre de nouveau, car quelque chose a retiré la modification. Les programmes de sécurité le font souvent. Ctrl+Alt+Échap ne nécessite aucune modification.
settings-instead-portable = Cela nécessite la version installée.
settings-instead-running = Le programme d’installation fait la modification. Windows demande d’abord un administrateur.
settings-instead-unchanged = Rien n’a été modifié.
settings-instead-safe-mode = Rien n’a été modifié. Windows est en mode sans échec.
settings-instead-unusual-path = Rien n’a été modifié. Le chemin du dossier des programmes contient des caractères qu’une tâche planifiée de Windows ne peut pas utiliser.
settings-instead-path-filter = Rien n’a été modifié. Un autre outil a changé la façon dont Windows démarre son Gestionnaire des tâches.
settings-instead-policy = Rien n’a été modifié. Votre organisation ne vous permet pas d’ouvrir un gestionnaire des tâches.
settings-instead-app-locker = Rien n’a été modifié. Ce PC a des règles sur les programmes autorisés. Elles pourraient bloquer Tasklumen à tout moment, et alors aucun gestionnaire des tâches ne s’ouvrirait.
settings-instead-blocked = Rien n’a été modifié. Tasklumen ne peut pas démarrer à la place du Gestionnaire des tâches de Windows sur ce PC. Un programme de sécurité ou une règle de votre organisation le bloque peut-être.
settings-own = Gestionnaire des tâches de Windows
settings-own-text = Ouvre le Gestionnaire des tâches de Windows, même quand Tasklumen s’ouvre à sa place.
settings-own-open = Ouvrir
instead-ask = Ouvrir Tasklumen à la place du Gestionnaire des tâches de Windows ?
instead-ask-other = Maintenant, { $tool } s’ouvre à sa place. Tasklumen prend le relais, et désactiver cette option fait revenir { $tool } s’il est toujours là.
instead-ask-shortcut = Ctrl+Alt+Échap ouvre Tasklumen sans rien changer dans Windows, tant que Tasklumen reste dans la zone de notification. Si cela vous suffit, arrêtez-vous là.
instead-ask-change = Si vous activez cette option, Windows démarre Tasklumen à la place de son propre Gestionnaire des tâches. Pour cela, le programme d’installation définit une valeur dans le Registre et ajoute deux tâches planifiées, qui rétablissent le Gestionnaire des tâches de Windows si Tasklumen est endommagé. Le Gestionnaire des tâches de Windows lui-même n’est pas modifié.
instead-ask-security = Certains programmes de sécurité, comme Kaspersky et Malwarebytes, signalent ou retirent cette valeur, car des logiciels malveillants l’utilisent aussi. Vous pouvez la désactiver ici à tout moment. Sans Tasklumen, supprimez Tasklumen dans Paramètres > Applications, ou tapez ceci dans un terminal exécuté en tant qu’administrateur : { $command }
instead-ask-go = Activer

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = Mises à jour
settings-updates-check = Rechercher une nouvelle version une fois par jour
settings-updates-not-asked = Tasklumen ne demande rien tant que vous n’activez pas cette option. Il interroge alors GitHub, qui voit votre adresse IP, comme pour tout téléchargement.
settings-updates-off = Tasklumen ne demande rien. Le programme d’installation de la page des versions installe une version plus récente.
settings-updates-on = Tasklumen interroge GitHub une fois par jour, qui voit votre adresse IP, comme pour tout téléchargement.
settings-updates-no-keys = Cette version n’a pas encore de clés pour vérifier une nouvelle version, elle ne demande donc rien. Le programme d’installation de la page des versions installe une version plus récente.
settings-updates-asking = Recherche de la version la plus récente sur GitHub.
settings-updates-newest = C’est la version la plus récente.
settings-updates-newer = La version { $version } est sortie. Son programme d’installation, sur la page des versions, l’installe par-dessus celle-ci.
settings-updates-scoop = La version { $version } est sortie. Scoop met à jour cette copie : scoop update tasklumen
settings-updates-unverified = Les informations de mise à jour n’ont pas pu être vérifiées, rien n’en a donc été conservé.
settings-updates-unconfirmed = Impossible de confirmer qu’il s’agit de la version la plus récente.
settings-updates-unpublished = Il n’y a pas d’informations de mise à jour sur GitHub pour le moment. Tasklumen redemandera plus tard.
settings-updates-unreachable = GitHub est injoignable. Tasklumen redemandera plus tard.
settings-updates-now = Rechercher maintenant
settings-updates-here = La version { $version } est sortie, et cette copie peut l’installer.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = Version { $version }
settings-update-ready = « Installer » la télécharge depuis GitHub, et le programme d’installation la met en place après l’approbation de Windows. Tasklumen se ferme un instant puis se rouvre.
settings-update-ready-app = « Installer » la télécharge depuis GitHub et la met à la place de cette copie. Tasklumen se ferme un instant puis se rouvre avec la nouvelle version.
settings-update-downloading = Téléchargement : { $percent } % reçus.
settings-update-setup = Le programme d’installation l’installe. Windows demande d’abord un administrateur, et la fenêtre du programme d’installation montre la suite.
settings-update-exchanging = Les nouveaux fichiers prennent la place des anciens, et la nouvelle version démarre. Sa fenêtre remplace celle-ci.
settings-update-download-failed = Le téléchargement ne s’est pas terminé, et rien n’a été modifié. « Installer » réessaie.
settings-update-damaged = Le téléchargement ne correspondait pas à la version, même la deuxième fois, il a donc été supprimé et rien n’a été modifié.
settings-update-no-setup = Le programme d’installation de cette copie manque ou ne démarre pas. Le programme d’installation de la page des versions répare Tasklumen et installe la nouvelle version.
settings-update-not-installed = Le programme d’installation ne l’a pas installée, et rien n’a été modifié : sa fenêtre a dit pourquoi, ou personne n’a approuvé dans Windows.
settings-update-not-exchanged = Les nouveaux fichiers n’ont pas pu remplacer les anciens, et rien n’a été modifié : le dossier est peut-être en lecture seule, le disque plein, ou un fichier en cours d’utilisation. La page des versions propose aussi la nouvelle version.
settings-update-not-proven = La nouvelle version n’a pas affiché ses données à temps, ses fichiers ont donc été retirés et cette version est revenue. Rien d’autre n’a été modifié.
settings-update-install = Installer
settings-update-cancel = Annuler
settings-releases = Versions
settings-releases-text = Chaque version de Tasklumen avec son programme d’installation et ce qui a changé, sur GitHub.
settings-releases-open = Ouvrir
settings-crashes = Rapports de plantage
settings-crashes-send = Envoyer un rapport après un plantage
settings-crashes-no-server = Cette version n’a pas encore d’adresse pour les rapports de plantage. Elle n’écrit, ne demande et n’envoie rien.
settings-crashes-never-text = Rien n’est envoyé. Ce qu’un plantage a laissé sur ce PC est supprimé au démarrage suivant.
settings-crashes-ask-text = Après un plantage, le démarrage suivant montre le rapport entier et ne l’envoie que si vous êtes d’accord.
settings-crashes-always-text = Après un plantage, le démarrage suivant envoie le rapport sans poser de question : la version de Tasklumen, la version de Windows et l’endroit dans le code.
settings-crashes-sending = Envoi du rapport…
settings-crashes-sent = Le rapport a été envoyé.
settings-crashes-not-sent = Le rapport n’a pas pu être envoyé. Il reste sur ce PC jusqu’au démarrage suivant.
settings-crashes-refused = Le serveur n’a pas accepté le rapport, il a donc été supprimé.
settings-crashes-never = Jamais
settings-crashes-ask = Demander chaque fois
settings-crashes-always = Toujours
crash-ask = Tasklumen s’est fermé de façon inattendue. Envoyer un rapport ?
crash-ask-text = Voici le rapport entier. Il est envoyé à Solvaris, qui crée Tasklumen, et ne contient aucun nom de vos applications, de vos fichiers ou de personnes.
crash-ask-send = Envoyer
crash-ask-delete = Ne pas envoyer
widget-off = Désactivé
widget-small = Petit
widget-medium = Moyen
widget-large = Grand
widget-hide = Masquer le widget
ask-stay = Garder Tasklumen dans la zone de notification ?
ask-stay-text = Son icône montre l’occupation du processeur et s’allume quand Tasklumen trouve ce qui ralentit le PC. Un clic dessus ou Ctrl+Alt+Échap rouvre cette fenêtre. Vous pouvez changer cela dans les Paramètres.
ask-stay-text-taken = Son icône montre l’occupation du processeur et s’allume quand Tasklumen trouve ce qui ralentit le PC. Un clic dessus rouvre cette fenêtre. Vous pouvez changer cela dans les Paramètres.
ask-stay-button = Garder dans la zone de notification
ask-stay-quit = Quitter

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Ouvrir Tasklumen
tray-windows = Ouvrir le Gestionnaire des tâches de Windows
tray-give-up-admin = Rendre l’accès administrateur
tray-quit = Quitter
tray-no-window = La fenêtre n’a pas pu s’ouvrir. Le Gestionnaire des tâches de Windows s’ouvre à la place.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = Aujourd’hui
history-clear = Effacer l’historique
history-name = Nom
history-apps = { $count ->
    [one] { $count } application
   *[other] { $count } applications
}
history-cpu = Temps processeur, approximatif
history-io = Lu et écrit
history-net = Réseau
history-more = { $count ->
    [0] Autres applications et composants de Windows
    [one] { $count } autre application ou composant de Windows
   *[other] { $count } autres applications et composants de Windows
}
history-no-net = Impossible de lire l’utilisation du réseau. Cela nécessite le service Tasklumen, qui ne fonctionnait pas pendant que cette application était utilisée.
history-net-part = L’utilisation du réseau n’a été mesurée que pendant que le service Tasklumen fonctionnait.
history-nothing = { $days ->
    [1] Rien n’a encore été enregistré aujourd’hui.
   *[other] Rien n’a encore été enregistré ces { $days } derniers jours.
}
history-off = Il n’y a pas d’historique tant qu’il est désactivé. Vous pouvez l’activer dans les Paramètres.
history-since = Enregistré sur ce PC depuis le { $day } { $month ->
    [1] janvier
    [2] février
    [3] mars
    [4] avril
    [5] mai
    [6] juin
    [7] juillet
    [8] août
    [9] septembre
    [10] octobre
    [11] novembre
   *[12] décembre
}. Rien n’est connu d’avant.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] Rien n’a ralenti votre PC pendant la dernière heure.
    [one] Quelque chose a ralenti votre PC <b>une fois</b> pendant la dernière heure.
   *[other] Quelque chose a ralenti votre PC <b>{ $count } fois</b> pendant la dernière heure.
}
look-title-day = { $count ->
    [0] Rien n’a ralenti votre PC pendant les dernières 24 heures.
    [one] Quelque chose a ralenti votre PC <b>une fois</b> pendant les dernières 24 heures.
   *[other] Quelque chose a ralenti votre PC <b>{ $count } fois</b> pendant les dernières 24 heures.
}
look-title-week = { $count ->
    [0] Rien n’a ralenti votre PC ces 7 derniers jours.
    [one] Quelque chose a ralenti votre PC <b>une fois</b> ces 7 derniers jours.
   *[other] Quelque chose a ralenti votre PC <b>{ $count } fois</b> ces 7 derniers jours.
}
look-title-month = { $count ->
    [0] Rien n’a ralenti votre PC ces 30 derniers jours.
    [one] Quelque chose a ralenti votre PC <b>une fois</b> ces 30 derniers jours.
   *[other] Quelque chose a ralenti votre PC <b>{ $count } fois</b> ces 30 derniers jours.
}
look-off = La rétrospective nécessite l’historique.
look-open-settings = Ouvrir les Paramètres
look-back = Retour
look-yesterday = Hier
look-at-yesterday = Hier à { $time }
look-date = { $day } { $month ->
    [1] janvier
    [2] février
    [3] mars
    [4] avril
    [5] mai
    [6] juin
    [7] juillet
    [8] août
    [9] septembre
    [10] octobre
    [11] novembre
   *[12] décembre
}
look-seconds = { $seconds } s
look-minutes = { $minutes } min
look-hours = { $minutes ->
    [0] { $hours } h
   *[other] { $hours } h { $minutes } min
}
look-gap-times = De { $from } à { $to }
look-gap-off = Le PC était éteint
look-gap-asleep = Le PC était en veille
look-gap-paused = L’historique était suspendu
look-gap-not-running = Tasklumen ne fonctionnait pas
look-gap-unknown = Rien n’a été mesuré ici
look-said = Ce que Tasklumen a dit à { $time }
look-when = De { $from } à { $to }, { $length }.
look-show-app = Afficher { $app } dans Processus
look-app-gone = { $app } n’est pas en cours d’exécution.
look-open = Rétrospective
look-range-off = L’historique n’est pas conservé aussi longtemps.
look-list = Ce qui a ralenti le PC
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] Rien n’était au-dessus de la ligne.
    [one] Une fois au-dessus de la ligne.
   *[other] { $count } fois au-dessus de la ligne.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = A le plus utilisé le processeur, en moyenne
past-memory = A le plus utilisé la mémoire, en moyenne
past-nothing = Rien n’a été enregistré pendant cette période.
past-since = Enregistré depuis : { $day } { $time }
past-until = Enregistré jusqu’à : { $day } { $time }
ps-more = { $count ->
    [one] Il y en a 1 de plus. Ajoutez --all pour le voir.
   *[other] Il y en a { $count } de plus. Ajoutez --all pour les voir.
}

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = Thème
theme-windows = Comme Windows
theme-light = Clair
theme-dark = Sombre
theme-accent = Utiliser la couleur d’accentuation de Windows
theme-contrast = Un thème de contraste de Windows est activé. Il est utilisé à la place de ce choix.
theme-replaced = { $count ->
    [one] { $count } couleur a été remplacée, car elle était difficile à lire : { $names }
   *[other] { $count } couleurs ont été remplacées, car elles étaient difficiles à lire : { $names }
}
theme-refused = Ce fichier n’est pas un thème Tasklumen.

## For the screen reader only

a11y-head = { $head }. { $text }
a11y-percent = { $value } pour cent
a11y-kilobytes = { $count ->
    [one] { $value } kilooctet
   *[other] { $value } kilooctets
}
a11y-megabytes = { $count ->
    [one] { $value } mégaoctet
   *[other] { $value } mégaoctets
}
a11y-gigabytes = { $count ->
    [one] { $value } gigaoctet
   *[other] { $value } gigaoctets
}
a11y-kilobits = { $count ->
    [one] { $value } kilobit
   *[other] { $value } kilobits
}
a11y-megabits = { $count ->
    [one] { $value } mégabit
   *[other] { $value } mégabits
}
a11y-gigabits = { $count ->
    [one] { $value } gigabit
   *[other] { $value } gigabits
}
a11y-per-second = { $value } par seconde
a11y-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}
a11y-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
a11y-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}
a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, nommée dans la phrase
a11y-row-lit = { $name }, nommée dans la phrase
a11y-show-in = { $words }, afficher dans { $page }
a11y-others = Toutes les autres ensemble, { $value }
a11y-free = Libre, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } sur { $total }
a11y-reading-over = { $resource }, { $value }, au-dessus de sa marque de { $limit }
a11y-series = { $title }. Maintenant { $now }, minimum { $low }, maximum { $high }.
a11y-series-limit = { $title }. Maintenant { $now }, minimum { $low }, maximum { $high }. La marque est à { $limit }.
a11y-series-none = { $title }. Aucune mesure pendant cette période.
a11y-no-reading = aucune mesure
a11y-hour = La dernière heure. { $count ->
    [0] Aucune minute n’était au-dessus de la ligne.
    [one] { $count } minute était au-dessus de la ligne.
   *[other] { $count } minutes étaient au-dessus de la ligne.
}
a11y-tile = { $app }, { $value } sur { $total }
a11y-missing = { $reading } : lecture impossible, { $why }
a11y-by-app = { $resource } par application
a11y-devices = Composants
a11y-device-lit = { $reading }, signalé sur la page « { $page } »
a11y-adapter = { $name }, reçu { $down }, envoyé { $up }
a11y-range = Période affichée
a11y-core = Cœur { $core }, maintenant { $now }, maximum { $high }
a11y-core-two = Cœur { $core }, premier thread maintenant { $now }, maximum { $high }, second thread maintenant { $other }, maximum { $other-high }
a11y-thread = Thread { $core }, maintenant { $now }, maximum { $high }
a11y-sorted-a = Trié par { $column }, de A à Z
a11y-sorted = Trié par { $column }, du plus grand au plus petit
a11y-sorted-up = Trié par { $column }, du plus petit au plus grand

## The names of groups that are parts of Windows
title-shared-host = Hôte de service ({ $count } services)
title-nothing-to-see = (nom sans caractères visibles)
title-virtual-machines = Machines virtuelles

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = Application, page, commande, fichier ou port
palette-esc = Échap
palette-find = Rechercher
palette-apps = Applications et processus
palette-commands = Commandes
palette-pages = Pages
palette-history = Historique
palette-numbers = Chiffres
palette-services = Services
palette-last = Utilisé récemment
palette-find-path = Quelle application utilise ce fichier ou ce dossier ?
palette-find-port = Quelle application utilise le port { $port } ?
palette-ask-close = Demander à { $app } de se fermer
palette-end = Terminer { $app }…
palette-file = Ouvrir l’emplacement du fichier de { $app }
palette-ended = Terminé
palette-pause-hour = Suspendre l’historique pendant une heure
palette-pause-tomorrow = Suspendre l’historique jusqu’à demain
palette-save-copy = Enregistrer une copie de l’historique
palette-measure = Mesurer maintenant
palette-pause = Figer les chiffres
palette-go-on = Laisser les chiffres reprendre
# { $text } is what was typed.
palette-nothing = Rien ne s’appelle « { $text } ».
palette-what = Tapez le nom d’une application, d’une page, d’une commande ou d’un service, le chemin d’un fichier ou un numéro de port.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = Trouver qui utilise un fichier, un dossier ou un port
find-open = Rechercher un fichier ou un port
find-back = Retour à Processus
find-title = Quelle application l’utilise ?
find-field = Un fichier, un dossier ou un numéro de port
find-choose-file = Choisir un fichier
find-choose-folder = Choisir un dossier
find-wrong = Ce n’est ni un chemin ni un numéro de port.
find-hint-file = Un fichier ou un dossier
find-hint-file-what = Pourquoi un fichier ne peut pas être supprimé, déplacé ou renommé. Vous pouvez aussi le faire glisser ici.
find-hint-port = Un numéro de port
find-hint-port-what = Quelle application répond sur ce PC, par exemple 5173.
find-not-kept = Tasklumen ne conserve pas ce que vous recherchez.
find-looking = Recherche des applications qui l’utilisent…
find-looking-file = Recherche des applications qui utilisent ce fichier…
find-looking-folder = Recherche des applications qui utilisent ce dossier…
find-looking-port = Recherche de l’application qui utilise le port { $port }…
find-stop = Arrêter la recherche
find-seconds = Cela prend 3 secondes au plus.
find-file = { $app } a ce fichier ouvert.
find-file-many = { $count ->
    [one] <b>{ $count } application</b> a ce fichier ouvert.
   *[other] <b>{ $count } applications</b> ont ce fichier ouvert.
}
find-folder = { $app } utilise un élément de ce dossier.
find-folder-many = { $count ->
    [one] <b>{ $count } application</b> utilise un élément de ce dossier.
   *[other] <b>{ $count } applications</b> utilisent des éléments de ce dossier.
}
find-port = { $app } utilise le port { $port }.
find-port-many = { $count ->
    [one] <b>{ $count } application</b> utilise le port { $port }.
   *[other] <b>{ $count } applications</b> utilisent le port { $port }.
}
find-nobody-file = <b>Aucune application</b> n’a ce fichier ouvert.
find-nobody-folder = <b>Aucune application</b> n’utilise ce dossier.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>Aucune application</b> trouvée.
find-nobody-port = <b>Aucune application</b> n’utilise le port { $port }.
find-nobody-port-why = Cette page continue de chercher, donc une application qui commence à l’utiliser apparaîtra ici.
find-port-left = Une application y a fermé une connexion. Windows garde le port réservé quelques minutes après.
find-permissions-file = Si Windows ne permet toujours pas de le supprimer ou de le déplacer, les autorisations du fichier en sont peut-être la cause.
find-permissions-folder = Si Windows ne permet toujours pas de le supprimer ou de le déplacer, les autorisations du dossier en sont peut-être la cause.
find-partial = La liste n’est peut-être pas complète.
find-partial-file = Certains processus appartiennent à Windows ou à un autre utilisateur et n’ont pas pu être vérifiés.
find-partial-folder = Certains processus appartiennent à Windows ou à un autre utilisateur et n’ont pas pu être vérifiés, et un grand dossier peut demander plus de 3 secondes.
find-partial-stopped = La recherche s’est arrêtée avant d’avoir fini.
find-only-this-pc = Seules les applications de ce PC sont visibles, pas celles de l’autre ordinateur.
find-likely-means = « Probable » signifie que Windows associe le fichier à cette application, mais que l’application n’a pas confirmé en avoir besoin.
find-again = Vérifier de nouveau
find-location = Ouvrir l’emplacement du fichier
find-location-failed = Impossible d’afficher cet emplacement.
find-nothing-there = Il n’y a rien à ce chemin.
find-nothing-there-why = Il a peut-être été déplacé, renommé ou supprimé.
find-denied = Windows ne permet pas à Tasklumen de l’examiner.
find-denied-why = Il appartient peut-être à Windows ou à un autre utilisateur.
find-failed = Tasklumen n’a pas pu l’examiner.
find-failed-why = Windows a signalé l’erreur { $code }.
find-ports-failed = Impossible de lire les ports.
find-server = Ce chemin mène à un autre ordinateur, <b>{ $server }</b>.
find-server-why = Pour y regarder, Windows se connecte à { $server } sous votre nom. Un serveur auquel vous ne faites pas confiance pourrait en profiter.
find-server-not-yet = Tasklumen ne l’a pas contacté. Il ne voit d’ailleurs que les applications de ce PC, pas celles de { $server }.
find-server-no = Ne pas regarder
find-server-yes = Regarder sur { $server }
find-app = Application
find-uses = Utilise
find-sure = Certitude
find-protocol = Protocole
find-here = Sur ce PC
find-there = Autre côté
find-certain = Certain
find-likely = Probable
find-folder-itself = Le dossier lui-même
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } et { $count } autres
find-more = et { $count } autres
find-rows-more = { $count ->
    [one] { $count } autre connexion n’est pas affichée.
   *[other] { $count } autres connexions ne sont pas affichées.
}
find-so-far = { $count } jusqu’ici
find-entries = { $count ->
    [one] { $count } entrée
   *[other] { $count } entrées
}
find-state-waiting = En attente de connexions
find-state-connected = Connecté
find-state-connecting = Connexion
find-state-closing = Fermeture
# UDP, which has no connections.
find-state-open = Ouvert
find-no-app = Impossible de lire l’application. Elle s’est terminée avant que Tasklumen puisse demander, ou elle vient de démarrer.
find-no-other-side = Pas encore d’autre côté. L’application attend une connexion.
find-no-other-side-udp = UDP fonctionne sans autre côté fixe.

## The question of the app while setup removes Tasklumen.

uninstall-ask = Supprimer aussi vos paramètres et l’historique ?
uninstall-text = Ils se trouvent dans { $folder }. Un historique supprimé ne peut pas être récupéré. Ce que vous conservez sera de nouveau là la prochaine fois que vous installerez Tasklumen.
# A copy for one user removes itself: Windows' own buttons Oui, Non and Annuler answer it.
uninstall-own-ask = Supprimer Tasklumen de ce PC ?
uninstall-own-data = Vos paramètres et l’historique se trouvent dans { $folder }. « Oui » les supprime aussi, et un historique supprimé ne peut pas être récupéré. « Non » les conserve pour la prochaine fois que vous installerez Tasklumen. « Annuler » ne change rien.
uninstall-own-running = Tasklumen ne s’est pas fermé, donc rien n’a été supprimé. Ouvrir le Gestionnaire des tâches de Windows pour le terminer ?
uninstall-own-in-use = Des programmes utilisent ces fichiers de Tasklumen : { $files }. Rien d’autre n’a été supprimé. Fermez ces programmes et supprimez de nouveau Tasklumen.
uninstall-own-program = Tasklumen a été supprimé, mais son dossier n’a pas pu l’être : { $folder }. Vous pouvez le supprimer vous-même.

## The page Now at the first start.

first-title = Bon à savoir
first-history = { $days ->
    [one] L’historique est conservé sur ce PC pendant { $days } jour
   *[other] L’historique est conservé sur ce PC pendant { $days } jours
}
first-history-text = Les noms des applications et ce qu’elles ont utilisé. Rien n’est envoyé.
first-off = Désactiver
first-settings = Tous les paramètres
