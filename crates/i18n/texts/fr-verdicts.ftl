### Tasklumen in French: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in French: mémoire, disque, lecteur, Gestionnaire des tâches, Sécurité Windows.
### Form of address: "vous". A button is an infinitive: "Afficher les performances", "Fin de tâche".
### Numbers arrive with a decimal comma and a space that does not break before "%". The same space stands before
### the colon, the question mark and inside the quotation marks.

verdict-checking = Vérification de ce que fait votre PC…
verdict-calm = Votre PC fonctionne normalement.<br/>Rien de ce que nous pouvons mesurer ne le ralentit.
verdict-calm-with-note = Votre PC fonctionne normalement.<br/>Bon à savoir :
verdict-unsure-normal = Nous ne savons pas ce qui semble lent. Le processeur, la mémoire et le disque paraissent normaux.
verdict-unsure-busy = Votre PC est occupé, mais aucune cause ne ressort.
verdict-unsure-missing = { $count ->
    [one] Nous ne sommes pas sûrs : { $count } mesure manque en ce moment.
   *[other] Nous ne sommes pas sûrs : { $count } mesures manquent en ce moment.
}
verdict-unsure-back = Nous ne sommes pas encore sûrs : certaines mesures manquaient il y a un instant.

mem-low-named = Votre PC manque de <res>mémoire</res> : { $free } libres sur { $total }.<br/><lit>{ $app }</lit> en utilise le plus, { $size }.
mem-low-growing = Votre PC manque de <res>mémoire</res>.<br/><lit>{ $app }</lit> est passée de { $from } à { $to }.
mem-low = Votre PC manque de <lit>mémoire</lit> : { $free } libres sur { $total }.
mem-commit = La <lit>mémoire</lit> de votre PC est presque épuisée, y compris l’espace disque qui sert de mémoire supplémentaire.
mem-commit-event = La <lit>mémoire</lit> de votre PC était presque épuisée ces dernières minutes.
mem-growing-minutes = { $minutes ->
    [one] <lit>{ $app }</lit> utilise de plus en plus de <res>mémoire</res> : de { $from } à { $to } en { $minutes } minute.
   *[other] <lit>{ $app }</lit> utilise de plus en plus de <res>mémoire</res> : de { $from } à { $to } en { $minutes } minutes.
}
mem-growing-hours = { $hours ->
    [one] <lit>{ $app }</lit> utilise de plus en plus de <res>mémoire</res> : de { $from } à { $to } en { $hours } heure.
   *[other] <lit>{ $app }</lit> utilise de plus en plus de <res>mémoire</res> : de { $from } à { $to } en { $hours } heures.
}

cpu-named = Le <res>processeur</res> est occupé à { $pct }.<br/><lit>{ $app }</lit> en utilise { $share }.
cpu-foreground = <lit>{ $app }</lit> travaille beaucoup : elle utilise { $share } du <res>processeur</res>.
cpu-many = { $count ->
    [one] <lit>Le processeur</lit> est occupé à { $pct }. { $count } application fait l’essentiel du travail.
   *[other] <lit>Le processeur</lit> est occupé à { $pct }. { $count } applications se partagent l’essentiel du travail.
}
cpu-busy = <lit>Le processeur</lit> est occupé à { $pct }.
cpu-driver = <lit>Le processeur</lit> est occupé par des signaux du matériel. Un périphérique ou son pilote a peut-être besoin d’attention.

disk-busy-named = Le <res>disque</res> est saturé.<br/><lit>{ $app }</lit> lit et écrit le plus, { $speed }.
disk-busy-likely = <lit>Le disque</lit> est saturé.<br/>{ $app } semble lire et écrire le plus.
disk-busy = <lit>Le disque</lit> est saturé, donc les applications et les fichiers mettent plus de temps à s’ouvrir.
disk-slow = <lit>Un disque</lit> répond très lentement : chaque demande prend { $latency }.
disk-silent = <lit>Un disque</lit> ne répond pas. Les applications qui en ont besoin doivent attendre.

throttle-heat = <lit>Votre PC</lit> est chaud et s’est ralenti à { $pct } de sa vitesse normale.
throttle-power = Le PC maintient le <lit>processeur</lit> à { $pct } de sa vitesse normale.
throttle-saver = <lit>Votre PC</lit> économise l’énergie, il est donc plus lent.

update-installing = <lit>Windows</lit> installe des mises à jour.<br/>Il utilise { $pct } du <res>processeur</res>.
update-installing-disk = <lit>Windows</lit> installe des mises à jour.<br/>Il effectue { $pct } de la <res>lecture et écriture</res>.
update-maintenance = <lit>Windows</lit> effectue la maintenance des mises à jour.<br/>Il utilise { $pct } du <res>processeur</res>.
update-maintenance-disk = <lit>Windows</lit> effectue la maintenance des mises à jour.<br/>Il effectue { $pct } de la <res>lecture et écriture</res>.
update-running = <lit>Windows</lit> installe des mises à jour.

av-scan = <lit>Sécurité Windows</lit> analyse vos fichiers.<br/>Elle utilise { $pct } du <res>processeur</res>.
av-scan-disk = <lit>Sécurité Windows</lit> analyse vos fichiers.<br/>Elle effectue { $pct } de la <res>lecture et écriture</res>.
av-scan-plain = <lit>Sécurité Windows</lit> analyse vos fichiers.
av-busy = <lit>Sécurité Windows</lit> utilise { $pct } du <res>processeur</res>.

gpu-busy = La <res>carte graphique</res> est occupée à { $pct }.<br/><lit>{ $app }</lit> l’utilise le plus.
gpu-busy-generic = <lit>La carte graphique</lit> est occupée à { $pct }.
gpu-memory = <lit>La mémoire graphique</lit> est presque pleine : { $size } sur { $total }.

startup-busy = { $count ->
    [one] <lit>Votre PC</lit> démarre encore. { $count } application est en train de s’ouvrir.
   *[other] <lit>Votre PC</lit> démarre encore. { $count } applications sont en train de s’ouvrir.
}

space-critical = <lit>Le lecteur { $drive }</lit> est plein : il ne reste que { $free } libres. Windows risque de ne pas fonctionner correctement.

net-full = <lit>Votre connexion réseau</lit> est saturée, donc les pages et les téléchargements peuvent être lents.
net-full-named = Votre <res>connexion réseau</res> est saturée.<br/><lit>{ $app }</lit> en utilise le plus, { $speed }.
net-loss = <lit>Votre réseau</lit> n’est pas fiable : { $pct } des données ont dû être renvoyées.
net-offline = <lit>Votre PC</lit> n’est pas connecté à Internet.

hung-named = <lit>{ $app }</lit> ne répond pas.
hung-many = { $count ->
    [one] <lit>{ $count } application</lit> ne répond pas.
   *[other] <lit>{ $count } applications</lit> ne répondent pas.
}

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } sature une partie du <res>processeur</res>. Elle ne peut peut-être pas aller plus vite.
disk-busy-other = <res>Le lecteur { $drive }</res> est saturé.
gpu-own = { $app } utilise toute la <res>carte graphique</res>. C’est normal pour les jeux et le montage vidéo.
space-low = <res>Le lecteur { $drive }</res> est presque plein : { $free } libres sur { $total }.
update-restart = Windows doit redémarrer pour finir d’installer les mises à jour.

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = C’est un peu mieux qu’avant. Ce message disparaît quand cela reste nettement mieux.
why-mem-paging = { $count ->
    [one] Windows doit lire sur le disque au lieu de la mémoire { $count } fois par seconde. Sur ce PC, la mémoire est faible quand il en reste { $limit } ou moins.
   *[other] Windows doit lire sur le disque au lieu de la mémoire { $count } fois par seconde. Sur ce PC, la mémoire est faible quand il en reste { $limit } ou moins.
}
why-mem-limit = Sur ce PC, la mémoire est faible quand il en reste { $limit } ou moins. Les applications peuvent alors répondre lentement.
why-mem-low-growing = { $free } libres sur { $total }. Sur ce PC, la mémoire est faible quand il en reste { $limit } ou moins.
why-mem-commit = { $size } sur { $total } sont utilisés, y compris la mémoire supplémentaire sur le disque. Si elle s’épuise, des applications peuvent ne pas s’ouvrir ou se fermer sans prévenir.
why-mem-commit-event = Windows l’a signalé. Une application s’est peut-être fermée d’elle-même.
why-mem-growing-service = Sa mémoire a augmenté sans cesse, et presque rien n’a été rendu. Redémarrer le PC libère cette mémoire.
why-mem-growing = Sa mémoire a augmenté sans cesse, et presque rien n’a été rendu. Pour certains travaux, c’est normal.
why-cpu-foreground = Vous utilisez cette application, cela peut donc être normal. D’autres applications devront peut-être attendre.
why-cpu-most = C’est plus que toutes les autres applications réunies. D’autres applications devront peut-être attendre.
why-cpu-busy = Avec un processeur aussi occupé, tout peut répondre lentement.
why-app-unknown = Pour l’instant, nous ne voyons pas quelle application en utilise le plus.
why-cpu-driver-one = Une partie du processeur passe { $pct } de son temps sur des signaux des périphériques. Normalement, ce n’est que quelques pour cent.
why-cpu-driver = Les signaux des périphériques prennent { $pct } du temps du processeur. Normalement, ce n’est que quelques pour cent.
why-disk-silent = { $count ->
    [one] Le disque est occupé depuis { $count } seconde sans terminer aucune demande. Si cela arrive souvent, copiez vos fichiers importants sur un autre disque.
   *[other] Le disque est occupé depuis { $count } secondes sans terminer aucune demande. Si cela arrive souvent, copiez vos fichiers importants sur un autre disque.
}
why-disk-wait = Chaque demande au disque prend { $latency }. Pour ce disque, moins de { $limit } est normal.
why-disk-likely = Chaque demande au disque prend { $latency }, alors que moins de { $limit } est normal. Tasklumen ne peut que deviner de quelle application il s’agit.
why-disk-slow = Pour le disque { $drive }, moins de { $limit } est normal. Si cela arrive souvent, copiez vos fichiers importants sur un autre disque.
why-disk-slow-plain = Pour ce disque, moins de { $limit } est normal. Si cela arrive souvent, copiez vos fichiers importants sur un autre disque.
why-throttle-heat = Le processeur ralentit jusqu’à ce qu’il ait refroidi. En attendant, toutes les applications sont plus lentes.
why-throttle-power-battery = Le PC fonctionne sur batterie, et beaucoup de portables sont alors plus lents. Brancher le chargeur peut aider.
why-throttle-power = Cela peut venir de la chaleur, d’un chargeur faible, des paramètres d’alimentation ou d’une limite du fabricant du PC.
why-throttle-power-desktop = Cela peut venir de la chaleur, des paramètres d’alimentation ou d’une limite du fabricant du PC.
why-throttle-saver = Windows est réglé pour économiser l’énergie. La batterie est à { $pct }.
why-throttle-saver-on = Windows est réglé pour économiser l’énergie. Vous pouvez le changer à tout moment.
why-update-long = Cela prend plus de temps que d’habitude. Redémarrer le PC peut aider.
why-update = Les mises à jour occupent le PC un moment, puis se terminent d’elles-mêmes. Vous pouvez continuer à travailler.
why-av-scan = Une analyse occupe le PC un moment, puis se termine d’elle-même. Vous pouvez continuer à travailler.
why-av-busy = Sécurité Windows vérifie chaque fichier que les applications ouvrent ou modifient, donc copier ou décompresser beaucoup de fichiers l’occupe.
why-gpu-shared = Aucune application n’en utilise la plus grande partie.
why-gpu-busy-one = En attendant, les vidéos et les fenêtres sur cette carte peuvent saccader. Votre PC a une autre carte.
why-gpu-busy = En attendant, les vidéos et d’autres applications peuvent saccader.
why-gpu-memory = S’il n’en reste plus, les jeux et les vidéos peuvent saccader.
why-startup = Cela s’améliore généralement au bout de quelques minutes.
why-space = Windows a besoin d’espace libre ici pour les mises à jour et ses propres fichiers.
why-space-memory = Windows utilise l’espace libre ici comme mémoire supplémentaire.
why-net-full-service = La connexion transfère maintenant { $speed } sur { $limit }. Quelle application l’utilise, seul le service Tasklumen peut le montrer.
why-net-full = La connexion transfère maintenant { $speed } sur { $limit }.
why-net-loss = Les causes courantes sont un signal Wi-Fi faible, un câble mal branché ou un routeur surchargé.
why-net-offline = Vérifiez le câble ou la connexion Wi-Fi. Les applications qui n’ont pas besoin d’Internet continuent de fonctionner.
why-hung-seconds = { $count ->
    [one] Sa fenêtre ne répond plus depuis { $count } seconde. L’application va peut-être encore finir son travail.
   *[other] Sa fenêtre ne répond plus depuis { $count } secondes. L’application va peut-être encore finir son travail.
}
why-hung-minutes = { $minutes ->
    [one] Sa fenêtre ne répond plus depuis { $minutes } minute. L’application va peut-être encore finir son travail.
   *[other] Sa fenêtre ne répond plus depuis { $minutes } minutes. L’application va peut-être encore finir son travail.
}
why-hung-hours = { $hours ->
    [one] Sa fenêtre ne répond plus depuis { $hours } heure.
   *[other] Sa fenêtre ne répond plus depuis { $hours } heures.
}
why-hung-many = Elles vont peut-être encore finir leur travail.
why-unsure-over = Le processeur, la mémoire et le disque paraissent de nouveau normaux.
why-unsure-cpu-one = Ces 20 dernières secondes, le processeur était occupé à { $pct }, dont plus de la moitié par une seule application. D’autres applications peuvent répondre un peu plus lentement.
why-unsure-cpu = Ces 20 dernières secondes, le processeur était occupé à { $pct } en moyenne. Les applications peuvent répondre un peu plus lentement.
why-unsure-disk = Ces 20 dernières secondes, le disque était occupé { $pct } du temps, et chaque demande prenait { $latency }. Ouvrir et enregistrer des fichiers peut prendre plus de temps.
why-unsure-mem = Ces 20 dernières secondes, { $free } de mémoire étaient libres sur { $total }. Passer d’une application à l’autre peut prendre plus de temps.
why-unsure-missing = Il manque : { $names }.
why-unsure-back = Toutes les mesures sont revenues. Cela prend encore quelques secondes.
why-unsure-speed = Mais le PC maintient le processeur à { $pct } de sa vitesse normale. Vous le sentez peut-être.
why-unsure-low = Mais le processeur est occupé à { $pct }, en partie par un travail qui laisse passer les autres applications. Vous le sentez peut-être.
why-unsure-also = La ligne ci-dessous peut y être liée. Sinon, enregistrez une minute pendant que c’est lent.
why-unsure-normal = Si vous le pouvez, enregistrez une minute pendant que c’est lent. La personne qui vous aide verra dans le fichier ce qui s’est passé.

## The names of missing readings, for $names and for the full list.

list-join = { $first }, { $second }
reading-processor = processeur
reading-memory = mémoire
reading-disk = disque
reading-network = réseau
reading-graphics = carte graphique
reading-hung = applications qui ne répondent pas
reading-services = services Windows
reading-events = événements Windows
reading-power = limites d’alimentation et de vitesse

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = { $count ->
    [one] Très sûr, mesuré pendant { $count } seconde.
   *[other] Très sûr, mesuré pendant { $count } secondes.
}
sure-medium-seconds = { $count ->
    [one] Assez sûr, mesuré pendant { $count } seconde.
   *[other] Assez sûr, mesuré pendant { $count } secondes.
}
sure-high-minutes = { $count ->
    [one] Très sûr, mesuré pendant { $count } minute.
   *[other] Très sûr, mesuré pendant { $count } minutes.
}
sure-medium-minutes = { $count ->
    [one] Assez sûr, mesuré pendant { $count } minute.
   *[other] Assez sûr, mesuré pendant { $count } minutes.
}
sure-high-hours = { $count ->
    [one] Très sûr, mesuré pendant { $count } heure.
   *[other] Très sûr, mesuré pendant { $count } heures.
}
sure-medium-hours = { $count ->
    [one] Assez sûr, mesuré pendant { $count } heure.
   *[other] Assez sûr, mesuré pendant { $count } heures.
}
sure-high-reported = Très sûr, signalé par Windows.
sure-medium-reported = Assez sûr, signalé par Windows.
sure-early = { $needed ->
    [one] Résultat provisoire, mesure en cours : { $count } sur { $needed } seconde.
   *[other] Résultat provisoire, mesure en cours : { $count } sur { $needed } secondes.
}
sure-early-once = { $count ->
    [one] Résultat provisoire, mesuré seulement pendant { $count } seconde.
   *[other] Résultat provisoire, mesuré seulement pendant { $count } secondes.
}
label-early = Résultat provisoire, mesure en cours
label-ended = C’était à l’instant, nouvelle mesure en cours
measured-seconds = { $count ->
    [one] Mesuré pendant { $count } seconde.
   *[other] Mesuré pendant { $count } secondes.
}
measured-minutes = { $count ->
    [one] Mesuré pendant { $count } minute.
   *[other] Mesuré pendant { $count } minutes.
}
measured-hours = { $count ->
    [one] Mesuré pendant { $count } heure.
   *[other] Mesuré pendant { $count } heures.
}
checking-progress = { $needed ->
    [one] { $count } sur { $needed } seconde
   *[other] { $count } sur { $needed } secondes
}

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = Libère environ { $size }. Enregistrez d’abord votre travail dans l’application : toutes ne le demandent pas.
note-close-processor = Libère environ { $share } du processeur. Enregistrez d’abord votre travail dans l’application : toutes ne le demandent pas.
note-close = Enregistrez d’abord votre travail dans l’application : toutes ne le demandent pas.
note-reopen = Enregistrez d’abord votre travail dans l’application : toutes ne le demandent pas. Rouverte, elle utilise en général moins de mémoire.
note-hung-explorer = Mieux vaut attendre un peu. Si vous le fermez, la barre des tâches et le bureau se ferment aussi.
note-hung = Vous pouvez l’y fermer. Le travail non enregistré est alors perdu.
note-hung-many = Vous pouvez les y fermer. Le travail non enregistré est alors perdu.
note-processes = Affiche toutes les applications, les plus occupées d’abord.
note-processes-plain = Affiche toutes les applications et ce qu’elles utilisent.
note-startup = Vous y choisissez les applications qui démarrent à l’ouverture de session.
note-settings-update = Vous pouvez y suspendre les mises à jour.
note-settings-maintenance = Vous y voyez les mises à jour installées.
note-settings-scan = Vous y voyez les analyses de Sécurité Windows.
note-settings-security = Vous y voyez ce que fait Sécurité Windows.
note-settings-saver = Vous pouvez y désactiver l’économiseur d’énergie.
note-settings-storage = Windows y montre ce qui occupe de l’espace.
note-settings-network = Vous pouvez y vérifier la connexion.
note-cooling = Montre quelques gestes simples qui peuvent aider.
note-record = Rien n’est envoyé. L’enregistrement n’est conservé que si vous l’enregistrez.
action-ask-close = Demander à { $app } de se fermer
action-show-app = Afficher cette application
action-about-service = À propos du service
action-show-memory = Afficher ce qui utilise la mémoire
action-show-processes = Afficher les applications par utilisation
action-show-details = Afficher les détails du processus
action-show-performance = Afficher les performances
action-show-startup = Afficher les applications de démarrage
action-open-settings = Ouvrir les Paramètres Windows
action-open-security = Ouvrir Sécurité Windows
action-cooling-help = Afficher des conseils de refroidissement
action-record = Enregistrer une minute sur ce PC
action-feels-slow = C’est toujours lent
nav-look-back = Rétrospective

## The picture (proof.md 6).

title-windows-update = Windows Update
title-windows-security = Sécurité Windows
chart-disk = Le disque pendant la dernière minute
now-in-all = au total
now-no-app = utilisé par aucune application
now-ago-minutes = { $minutes ->
    [one] il y a { $minutes } min
   *[other] il y a { $minutes } min
}
now-ago-hours = { $hours ->
    [one] il y a { $hours } h
   *[other] il y a { $hours } h
}

## The last hour on the calm page (proof.md 7).

now-hour-line = Au-dessus de cette ligne, un PC peut sembler lent
now-hour-gap-before = Rien d’enregistré
now-hour-gap = Tasklumen ne fonctionnait pas
now-hour-gap-inside = Rien n’a été mesuré ici
span-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}
span-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
span-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what } : { $app }
short-with-app-likely = { $what }, probablement { $app }
short-memory = Mémoire faible
short-commit = Mémoire presque épuisée
short-growing = Mémoire en hausse
short-processor = Processeur occupé
short-driver = Processeur occupé par les périphériques
short-one-core = Une partie du processeur saturée
short-disk = Disque occupé
short-drive-busy = Lecteur { $drive } occupé
short-disk-slow = Disque lent
short-heat = Ralenti par la chaleur
short-power = Ralenti par une limite d’alimentation
short-saver = Économiseur d’énergie activé
short-update = Mises à jour Windows
short-restart = Redémarrage nécessaire pour les mises à jour
short-scan = Analyse de sécurité
short-security = Sécurité Windows occupée
short-graphics = Carte graphique occupée
short-graphics-memory = Mémoire graphique presque pleine
short-startup = Démarrage du PC
short-space-low = Lecteur { $drive } presque plein
short-space = Lecteur { $drive } plein
short-network = Réseau saturé
short-loss = Réseau peu fiable
short-offline = Pas d’Internet
short-hung = Application qui ne répond pas
short-hung-many = Applications qui ne répondent pas
short-calm = Fonctionne normalement
short-unsure = Occupé, cause incertaine
short-no-reading = Mesures manquantes
short-marked-slow = Signalé comme lent
short-checking = Vérification

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = Le <res>processeur</res> est occupé à { $pct } et maintenu à { $limit } de sa vitesse normale.
head-processor-low = Le <res>processeur</res> est occupé à { $pct }, en partie par un travail qui laisse passer les autres applications.
head-processor-normal = Le <res>processeur</res> est occupé à { $pct }. C’est normal.
head-processor = Le <res>processeur</res> est occupé à { $pct }.
head-memory-low = La <res>mémoire</res> devient faible : { $free } libres sur { $total }.
head-memory-commit = La <res>mémoire</res> est presque épuisée : { $size } utilisés sur { $total }, y compris la mémoire supplémentaire sur le disque.
head-memory-normal = <res>Mémoire</res> : { $free } libres sur { $total }. C’est suffisant.
head-memory = <res>Mémoire</res> : { $free } libres sur { $total }.
head-disk-silent = { $count ->
    [one] Le <res>disque { $drive }</res> est occupé depuis { $count } seconde sans terminer aucune demande.
   *[other] Le <res>disque { $drive }</res> est occupé depuis { $count } secondes sans terminer aucune demande.
}
head-disk-plain = Le <res>disque { $drive }</res> est occupé { $pct } du temps.
head-disk-fast = Le <res>disque { $drive }</res> est occupé { $pct } du temps et répond vite : { $latency } par demande.
head-disk-normal = Le <res>disque { $drive }</res> est occupé { $pct } du temps. C’est normal.
head-disk = Le <res>disque { $drive }</res> est occupé { $pct } du temps. Chaque demande prend { $latency }.
head-network-full = <res>{ $name }</res> transfère { $speed } sur { $limit }.
head-network-loss = <res>{ $name }</res> n’est pas fiable : { $pct } des données ont dû être renvoyées.
head-network = <res>{ $name }</res> : réception { $down }, envoi { $up }.
head-graphics-memory = <res>{ $name }</res> manque de mémoire : { $size } utilisés sur { $total }.
head-graphics-normal = <res>{ $name }</res> est occupée à { $pct }. C’est normal.
head-graphics = <res>{ $name }</res> est occupée à { $pct }.
head-missing = <res>{ $name }</res> : aucune mesure en ce moment.

## The lines in the charts (proof.md 11).

line-busy = Très occupé à partir d’ici
line-low = Presque plein à partir d’ici
line-slow = Lent à partir d’ici : { $limit }
line-full = Considéré comme plein à partir d’ici : { $limit }

## The processes inside an app (proof.md 12).

role-main = Processus principal
row-window-more = { $count ->
    [one] { $title } et { $count } autre
   *[other] { $title } et { $count } autres
}
row-more = { $count ->
    [one] { $count } autre processus
   *[other] { $count } autres processus
}
