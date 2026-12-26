## Téléchargement et premier démarrage

### Quel fichier me faut-il ? {#which-file}

La plupart des PC sont des x64. Paramètres > Système > Informations système indique le type du vôtre. Le programme d’installation installe Tasklumen pour tous sur le PC, ce qui demande un administrateur, ou seulement pour vous, ce qui n’en demande pas. La copie portable est un fichier ZIP : décompressez-le et démarrez `tasklumen.exe`. Les fichiers sont sur la [page d’accueil](/#download).

### Avec quelles versions de Windows fonctionne-t-il ? {#windows}

Windows 10 22H2 ou Windows 11, x64 ou ARM64. Il n’a pas encore été testé sur Windows 10 : un [retour]({repo}/issues/new/choose) nous aide donc, même si tout va bien.

### Windows affiche « Windows a protégé votre ordinateur » {#smartscreen}

Les fichiers ne sont pas encore signés, donc Windows ne les connaît pas. Si vous avez téléchargé le fichier sur ce site ou sur notre [page des versions]({repo}/releases) et que vous voulez continuer, choisissez *Informations complémentaires*, puis *Exécuter quand même*. Sur un PC d’entreprise, l’entreprise peut l’interdire.

La [politique de signature du code](/code-signing-policy/) explique comment vérifier que vous avez bien le fichier que nous avons publié.

### Tasklumen ne démarre pas, et le Contrôle intelligent des applications est activé {#smart-app-control}

Le Contrôle intelligent des applications (Smart App Control) est une partie de Windows 11 qui bloque les programmes sans signature qu’elle ne connaît pas. Il ne permet pas d’exception pour un seul programme. Attendez une version signée. Ne désactivez pas la protection pour nous.

### Mon antivirus signale Tasklumen {#antivirus}

Un programme nouveau et peu répandu est parfois signalé par erreur. Ne désactivez pas l’antivirus pour nous. [Indiquez-nous]({repo}/issues/new/choose) son nom, le nom de la détection et la version de Tasklumen.

### Quelqu’un me demande de coller une commande {#commands}

Ce n’est pas nous. Personne du projet ne vous contactera de sa propre initiative pour vous demander de coller une commande, de désactiver une protection de Windows ou d’installer un certificat. Tasklumen est publié à un seul endroit : les [versions sur GitHub]({repo}/releases).

## Au quotidien

### Comment l’ouvrir rapidement ? {#shortcut}

Quand vous fermez la fenêtre pour la première fois, Tasklumen demande s’il doit rester dans la zone de notification. Tant qu’il y est, Ctrl+Alt+Échap l’ouvre, et rien ne change dans Windows.

### Peut-il s’ouvrir à la place du Gestionnaire des tâches de Windows ? {#instead}

Oui, dans la copie installée pour tous. Dans les Paramètres, sous Gestionnaire des tâches, activez « Ouvrir Tasklumen à la place ». Ctrl+Maj+Échap et le menu de la barre des tâches ouvrent alors Tasklumen. Windows demande d’abord un administrateur.

Pour cela, une valeur du Registre change, et deux tâches planifiées rétablissent le Gestionnaire des tâches de Windows si Tasklumen est endommagé. Le Gestionnaire des tâches lui-même n’est pas modifié. Des logiciels malveillants utilisent aussi cette valeur : certains programmes de sécurité la signalent ou la retirent donc. Vous pouvez désactiver cette option à tout moment.

### Il dit que mon PC fonctionne normalement, mais je le trouve lent {#still-slow}

Tasklumen ne nomme une cause que s’il peut la mesurer. Choisissez « C’est toujours lent » sur la page Maintenant. « Enregistrer une minute sur ce PC » crée ensuite un enregistrement que vous pouvez sauvegarder et joindre à un [signalement]({repo}/issues/new/choose). Vos applications y sont nommées App-A, App-B, etc.

### Pourquoi la température du processeur manque-t-elle ? {#temperature}

Sur beaucoup de PC, seul un pilote peut la lire, et Tasklumen n’en installe aucun. Une valeur qu’il ne peut pas lire est indiquée comme manquante, jamais comme nulle.

### Quelles langues parle-t-il ? {#languages}

La langue d’affichage de Windows si Tasklumen la connaît, sinon l’anglais. Il connaît l’anglais, l’hébreu, l’allemand, l’espagnol, le français, le portugais, le russe, le chinois et le japonais.

### Fonctionne-t-il avec un lecteur d’écran ? {#screen-reader}

Oui, avec le Narrateur : sur toutes les pages, dans les questions, les menus, la petite fenêtre de la zone de notification et le widget. Il suit aussi les thèmes de contraste de Windows. Les détails se trouvent dans les [nouveautés](/whats-new/).

## Mettre à jour et supprimer

### Comment le mettre à jour ? {#update}

Si vous avez accepté pendant l’installation ou dans les Paramètres, Tasklumen demande une fois par jour à GitHub s’il existe une nouvelle version, et ne l’installe que si vous cliquez sur « Installer ». Vous pouvez aussi télécharger le nouveau programme d’installation et le démarrer. Il met la nouvelle version à la place de l’ancienne, même si Tasklumen est ouvert, et vos paramètres et l’historique restent. Les versions antérieures à la 1.0.0 ne recherchent pas de nouvelle version : installez une fois la 1.0.0 par-dessus, à la main.

### Comment le supprimer ? {#remove}

Dans Windows, ouvrez Paramètres > Applications et désinstallez Tasklumen. Il demande s’il faut supprimer aussi vos paramètres et l’historique. Pour une copie portable, désactivez « Démarrer avec Windows » dans ses Paramètres si vous l’aviez activé, quittez-la et supprimez son dossier.

## Vos données

### Envoie-t-il quelque chose ? {#sends}

Seulement si vous acceptez la recherche de mises à jour : il demande alors une fois par jour à GitHub quelle est la version la plus récente, et GitHub voit votre adresse IP. Les détails se trouvent sur la page [Confidentialité](/privacy/).

### Où se trouve l’historique ? {#history}

Dans `%LOCALAPPDATA%\Tasklumen`, ou à côté du programme pour une copie portable. Dans les Paramètres, vous pouvez le désactiver, le suspendre, le conserver pendant 1, 7 ou 30 jours, ou le supprimer.

## En cas de problème

### Où signaler un problème ? {#report}

[Sur GitHub]({repo}/issues/new/choose). Le formulaire, en anglais, demande la version, indiquée dans les Paramètres, et ce que dit `tl doctor`. Les tickets sont publics : n’y mettez pas de noms de fichiers ni de personnes. Pour un problème de sécurité, utilisez le [formulaire privé]({repo}/security/advisories/new).
