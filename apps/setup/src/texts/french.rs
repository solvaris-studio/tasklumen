use super::{Language, Texts};

pub(super) static TEXTS: Texts = Texts {
    language: Language::French,
    title: "Installation de Tasklumen",

    install: "Installer Tasklumen {version}",
    update: "Mettre à jour Tasklumen {installed} vers {version}",
    mend: "Vérifier et réparer Tasklumen {version}",
    about_install: "Tasklumen montre ce qui ralentit ce PC. Si une copie installée seulement pour \
                    vous est en cours d’exécution, le programme d’installation la ferme.",
    about_service: "Pour tous, le programme d’installation place Tasklumen dans le dossier des \
                    programmes et ajoute un service. Il ne s’exécute que lorsque Tasklumen en a \
                    besoin, et lit ce que Windows ne montre à personne d’autre.",
    about_replacement: "Le Gestionnaire des tâches de Windows reste comme il est. Dans la copie \
                        pour tous les utilisateurs, les paramètres vous laissent choisir lequel \
                        des deux s’ouvre avec Ctrl+Maj+Échap.",
    about_update: "Le programme d’installation ferme Tasklumen pendant qu’il échange les fichiers. \
                   Si la nouvelle version ne fonctionne pas sur ce PC, l’ancienne revient.",
    about_mend: "Le programme d’installation compare chaque fichier de cette version à sa propre \
                 copie, et remplace ce qui est endommagé ou manquant.",
    privacy: "Politique de confidentialité",
    for_all: "Installer pour tous sur ce PC",
    for_me: "Installer seulement pour moi",
    for_me_note: "Aucun administrateur n’est nécessaire. Cette copie voit moins de choses de \
                  Windows et des autres utilisateurs.",
    start_update: "Mettre à jour",
    start_mend: "Vérifier et réparer",
    administrator: "Windows demande un administrateur.",
    update_check: "Rechercher une nouvelle version une fois par jour",

    installing: "Installation de Tasklumen en cours",
    updating: "Mise à jour de Tasklumen en cours",
    mending: "Vérification de Tasklumen en cours",
    removing: "Suppression de Tasklumen en cours",
    replacing: "Modification d’un paramètre de Windows en cours",
    copying: "Copie des fichiers",
    service: "Configuration du service",
    launcher: "Remplacement du programme qui ouvre Tasklumen",
    closing: "Fermeture de Tasklumen",
    starting: "Démarrage de Tasklumen",
    finishing: "Finalisation",
    going_back: "Cela n’a pas fonctionné. Tout redevient comme avant.",
    taking_away: "Suppression des fichiers",
    stay_on: "Le programme d’installation modifie les fichiers de Tasklumen. Il lui faut un \
              moment.",

    held_open: "Un autre programme utilise un fichier de Tasklumen",
    held_open_by: "{file} est ouvert dans {programs}. Fermez le programme et réessayez.",
    held_open_by_unknown: "Un programme a ouvert {file}, et Windows ne sait pas lequel. Fermez \
                           d’autres programmes et réessayez.",
    try_again: "Réessayer",
    stop: "Arrêter et tout annuler",
    other_copy: "Une autre copie de Tasklumen est en cours d’exécution",
    other_copy_text: "Elle n’appartient pas à cette installation. Fermez-la : cliquez avec le \
                      bouton droit sur son icône près de l’horloge, puis sur « Quitter ».",
    is_closed: "Elle est fermée maintenant",
    app_stays: "Tasklumen ne se ferme pas",
    app_stays_text: "Attendez encore un peu, ou terminez-le dans le Gestionnaire des tâches de \
                     Windows. Si vous continuez quand même, ses paramètres et son historique \
                     restent sur ce PC.",
    wait_longer: "Attendre encore",
    open_task_manager: "Ouvrir le Gestionnaire des tâches de Windows",
    go_on: "Continuer quand même",
    older: "Une version plus récente est installée",
    older_text: "La version {installed} est sur ce PC, et {version} est plus ancienne. La plus \
                 ancienne ne comprend peut-être pas tous les paramètres.",
    install_older: "Installer la version plus ancienne",

    installed: "Tasklumen {version} est installé",
    in_start_menu: "Vous le trouvez dans le menu Démarrer.",
    close_other_first: "Une autre copie de Tasklumen est encore en cours d’exécution. Fermez-la \
                        avant d’ouvrir celle-ci depuis le menu Démarrer.",
    in_order: "Tasklumen {version} est en ordre",
    in_order_text: "Tous les fichiers sont corrects, et le service répond.",
    removed: "Tasklumen a été supprimé",
    data_stays: "Ses paramètres et son historique sont encore dans ce dossier, et vous pouvez les \
                 supprimer : {folder}",
    later: "Les fichiers encore utilisés disparaîtront au prochain démarrage de Windows.",
    previous_is_gone: "Windows ouvre de nouveau son propre Gestionnaire des tâches. L’outil qui \
                       s’ouvrait avant Tasklumen n’existe plus : {tool}",
    other_tool_stays: "Entre-temps, un autre outil s’ouvre à la place du Gestionnaire des tâches \
                       de Windows, et le programme d’installation l’a laissé tel quel : {tool}",
    for_all_already: "Tasklumen est installé pour tous sur ce PC",
    for_all_already_text: "Une deuxième copie seulement pour vous ne s’ouvrirait jamais. Utilisez \
                           celle du menu Démarrer.",

    not_installed: "Tasklumen n’a pas pu être installé",
    not_updated: "Tasklumen n’a pas pu être mis à jour",
    not_mended: "Tasklumen n’a pas pu être réparé",
    not_removed: "Tasklumen n’a pas pu être supprimé",
    not_replaced: "Tasklumen ne peut pas s’ouvrir à la place du Gestionnaire des tâches de Windows",
    not_given_back: "Le Gestionnaire des tâches de Windows n’a pas pu être rétabli",
    nothing_changed: "Rien n’a été modifié.",
    unfinished: "Tout n’est pas encore en ordre. Redémarrez le programme d’installation, ou ouvrez \
                 les paramètres de Windows, allez dans les applications et choisissez « Modifier » \
                 pour Tasklumen.",
    by_hand: "Si Ctrl+Maj+Échap n’ouvre rien, ouvrez un terminal en tant qu’administrateur et \
              exécutez cette commande. Windows ouvrira ensuite de nouveau son propre Gestionnaire \
              des tâches :",
    misuse: "Le programme d’installation ne sait pas quoi faire",
    misuse_text: "Démarrez-le sans aucun mot après son nom.",
    show_details: "Afficher les détails",
    hide_details: "Masquer les détails",

    busy: "Le programme d’installation est déjà en cours d’exécution. Attendez qu’il ait terminé, \
           et réessayez.",
    no_administrator: "Cela nécessite les droits d’un administrateur, et Windows ne les demande \
                       pas sur ce PC. Ouvrez une session avec le compte d’un administrateur, et \
                       démarrez-y le programme d’installation.",
    windows_says: "Message de Windows : {message}",
    journal_of: "Le programme d’installation de la version {version} a commencé quelque chose ici \
                 et ne l’a pas terminé. Démarrez de nouveau cette version du programme \
                 d’installation, ou une plus récente.",
    journal_of_unknown: "Un programme d’installation plus récent a commencé quelque chose ici et \
                         ne l’a pas terminé. Téléchargez la dernière version du programme \
                         d’installation et démarrez-la.",
    not_ours: "Le programme d’installation n’a pas créé ceci, il n’y touche donc pas : {path}",
    damaged: "Des fichiers de Tasklumen sont endommagés ou manquants. Téléchargez de nouveau le \
              programme d’installation et démarrez-le.",
    blocked: "{file} ne peut pas s’exécuter sur ce PC. Un programme de sécurité ou une règle de \
              votre organisation le bloque peut-être.",
    service_is_silent: "Le service Tasklumen ne répond pas.",
    app_stayed: "Tasklumen n’a pas pu être fermé.",
    no_user: "Personne n’a ouvert de session ici, la nouvelle version ne peut donc pas montrer \
              qu’elle fonctionne.",
    not_proven: "La nouvelle version n’a pas fonctionné sur ce PC.",
    package: "La mise à jour est endommagée, ou elle ne vient pas des créateurs de Tasklumen.",
    not_local: "La mise à jour doit se trouver sur un lecteur de ce PC.",
    too_old: "Cette version ne doit plus être installée. Téléchargez la plus récente.",
    newer_is_there: "La version plus récente {installed} est installée.",
    step_failed: "L’une des étapes n’a pas fonctionné.",
    only_installed: "Seule la copie dans le dossier des programmes peut le faire.",
    only_without_administrator: "Une copie seulement pour vous s’installe sans droits \
                                 d’administrateur. Démarrez le programme d’installation de façon \
                                 normale.",
    safe_mode: "Windows est en mode sans échec.",
    unusual_path: "Le chemin du dossier des programmes contient des caractères qu’une tâche \
                   planifiée de Windows ne peut pas utiliser.",
    path_filter: "Un autre outil a changé la façon dont Windows démarre son Gestionnaire des \
                  tâches.",
    policy: "Votre organisation ne vous permet pas d’ouvrir un gestionnaire des tâches.",
    app_locker: "Ce PC a des règles sur les programmes autorisés. Elles pourraient bloquer \
                 Tasklumen à tout moment, et alors aucun gestionnaire des tâches ne s’ouvrirait.",
    other_tool: "Cet outil s’ouvre à la place du Gestionnaire des tâches de Windows, et vous \
                 n’avez pas accepté d’y renoncer : {tool}",
};
