// The words of the site in French. The same names as in `en.mjs`; the build stops if one is missing.

export default {
  code: 'fr',
  lang: 'fr',
  dir: 'ltr',
  locale: 'fr_FR',
  path: '/fr/',
  name: 'Français',

  language: 'Langue',
  skip: 'Aller au contenu',
  menu: 'Pages',
  nav: { download: 'Télécharger', news: 'Nouveautés', help: 'Aide', privacy: 'Confidentialité' },

  home: {
    title: 'Tasklumen : un gestionnaire des tâches pour Windows qui vous dit pourquoi votre PC est lent',
    description:
      'Tasklumen s’ouvre sur une phrase simple qui dit ce qui ralentit votre PC, montre les mesures à l’appui et ce que vous pouvez faire. Gratuit et open source, pour Windows 10 et 11.',
    heading: 'Un gestionnaire des tâches pour Windows qui vous dit pourquoi votre PC est lent.',
    lead: 'Il commence par la conclusion : une phrase simple sur ce qui ralentit le PC, les mesures à l’appui et ce que vous pouvez faire. Les chiffres sont à un clic. Il propose, vous décidez.',
    get: 'Télécharger Tasklumen',
    getNote: 'Gratuit et open source, pour Windows 10 22H2 et Windows 11.',

    stories: 'Qu’est-ce qui ralentit ce PC ?',
    story: { memory: 'La mémoire', processor: 'Le processeur', disk: 'Le disque', calm: 'Rien' },
    storyAlt: {
      memory:
        'La page Maintenant dit : Votre PC manque de mémoire : 540 MB libres sur 16,0 GB. Northwind Browser en utilise le plus, 8,5 GB. En dessous se trouvent la raison, un bouton qui demande à Northwind Browser de se fermer, et des colonnes qui comparent ce qu’utilisent les applications. La colonne de Northwind Browser est éclairée.',
      processor:
        'La page Maintenant dit : Le processeur est occupé à 88 %. Lanternfish Video en utilise 82 %. En dessous se trouvent la raison, un bouton qui demande à Lanternfish Video de se fermer, et des colonnes qui comparent ce qu’utilisent les applications. La colonne de Lanternfish Video est éclairée.',
      disk: 'La page Maintenant dit : Le disque est saturé. Saltmarsh Backup lit et écrit le plus, 70 MB/s. En dessous se trouvent la raison, un bouton qui affiche les applications par utilisation, et des colonnes qui comparent ce qu’utilisent les applications. La colonne de Saltmarsh Backup est éclairée.',
      calm: 'La page Maintenant dit : Votre PC fonctionne normalement. Rien de ce que nous pouvons mesurer ne le ralentit. En dessous se trouvent un bouton pour le cas où il semble toujours lent, et la dernière heure, minute par minute. Rien n’est éclairé.',
    },
    pictures: 'Vraies images de Tasklumen en mode démonstration : un PC fictif avec des applications fictives.',

    demoText:
      'La démonstration est la même interface dans votre navigateur, avec un PC fictif. Elle ne se charge qu’après votre clic et ne lit rien sur votre PC.',
    demoButton: 'Essayer dans le navigateur',
    demoFrame: 'Tasklumen avec un PC fictif',
    demoLoading: 'Chargement de la démonstration…',
    demoReady: 'Pour quitter la démonstration au clavier, appuyez deux fois sur Échap.',
    demoFailed: 'Ce navigateur ne peut pas exécuter la démonstration.',

    does: 'Ce qu’il fait',
    lookBack: 'Il revient en arrière',
    lookBackText:
      'Qu’est-ce qui a ralenti le PC il y a dix minutes, ou mardi dernier ? Vous voyez chaque ralentissement, avec ce que Tasklumen a dit à ce moment-là. L’historique de 30 jours reste sur votre PC, et vous pouvez le désactiver ou le supprimer dans les Paramètres.',
    lookBackAlt:
      'La page Rétrospective dit : Quelque chose a ralenti votre PC 2 fois pendant les dernières 24 heures. Un graphique montre quand, et une liste indique le processeur à 19:09, à cause de Lanternfish Video, et les mises à jour Windows à 16:47.',
    processes: 'Il a toutes les pages du Gestionnaire des tâches',
    processesText:
      'Processus, performances, historique des applications, applications de démarrage, utilisateurs, détails et services. Une valeur qu’il ne peut pas lire est indiquée comme manquante, jamais comme nulle.',
    processesAlt:
      'La page Processus dit : 187 processus utilisent 14,7 GB de mémoire. Le tableau en dessous est trié par mémoire, avec une barre pour chaque application.',
    more: [
      [
        'Il le dit quand aucune cause ne ressort',
        'Une mémoire pleine, un disque qui ne suit plus, un processeur ralenti par la chaleur, une mise à jour en arrière-plan : chaque cas a sa propre règle, avec des mesures à l’appui. Si rien ne correspond, la phrase le dit.',
      ],
      [
        'Il trouve ce qui garde un fichier ouvert',
        '« Rechercher un fichier ou un port » nomme le programme qui garde un fichier ou un dossier ouvert, ou qui utilise un port réseau.',
      ],
      [
        'Il demande avant de terminer quoi que ce soit',
        '« Demander la fermeture » vient en premier, pour que l’application puisse vous proposer d’enregistrer votre travail. « Fin de tâche » dit ce qui sera perdu.',
      ],
    ],

    doesNot: 'Ce qu’il ne fait pas',
    doesNotList: [
      'Il ne termine et ne modifie rien de lui-même. Il propose, et vous cliquez.',
      'Il n’installe aucun pilote. C’est pourquoi la température du processeur manque sur beaucoup de PC.',
      'Il n’a ni compte, ni publicité, ni statistiques d’utilisation. Ce qu’il voit [reste sur votre PC](/privacy/).',
      'Il ne nettoie pas Windows, ne l’optimise pas et ne le répare pas.',
      'Il ne demande pas la raison à un modèle d’IA. La phrase vient de règles fixes, et les mesures à l’appui se trouvent en dessous.',
    ],

    download: 'Télécharger',
    version: 'Version {version}, publiée le {date}.',
    firstStart: 'Avant le premier démarrage',
    firstStartText: 'Les fichiers ne sont pas encore signés. Windows ne les connaît pas et peut donc vous avertir.',
    firstStartList: [
      'Votre navigateur peut dire que le fichier n’est pas souvent téléchargé.',
      'Windows peut afficher « Windows a protégé votre ordinateur ». Si vous avez téléchargé le fichier ici et que vous voulez continuer, choisissez *Informations complémentaires*, puis *Exécuter quand même*.',
      '**Si le Contrôle intelligent des applications (Smart App Control) est activé, Tasklumen ne démarrera probablement pas.** Windows 11 ne permet pas d’exception pour un seul programme. Attendez une version signée. Ne désactivez pas la protection pour nous.',
    ],
    signing: 'Les détails se trouvent dans la [politique de signature du code](/code-signing-policy/) (Code signing policy).',
    files: 'Fichiers',
    kindOfPc: 'La plupart des PC sont des x64. Paramètres > Système > Informations système indique le type du vôtre.',
    setup: 'Programme d’installation',
    setupText: 'Installe Tasklumen pour tous sur le PC, ce qui demande un administrateur, ou seulement pour vous, ce qui n’en demande pas.',
    portable: 'Copie portable',
    portableText: 'N’installe rien. Décompressez le fichier ZIP et démarrez `tasklumen.exe`.',
    fileLabel: { setup: 'Programme d’installation pour {arch}', portable: 'ZIP portable pour {arch}' },
    check: 'Vérifier le fichier téléchargé',
    checkText:
      'Comparez le SHA-256 de votre fichier à celui qui est indiqué ici. Cela montre d’où vient le fichier. Cela ne prouve pas qu’un programme est inoffensif. Le code source est public.',
    checkMore: 'GitHub a construit chaque fichier à partir du code source public et en garde une trace. Avec la ligne de commande de GitHub :',
    allReleases: '[Cette version sur GitHub]({page}), avec les précédentes',

    measured: 'Ce que nous avons mesuré',
    measuredText:
      'Mesuré sur un seul PC avec Windows 11 x64 : la version {version} telle qu’elle est publiée, en copie portable, pendant que d’autres programmes utilisaient de {othersLow} à {othersHigh} du processeur. Votre PC donnera d’autres chiffres.',
    measuredHead: ['Quoi', 'Résultat', 'Comment'],
    measuredRows: [
      ['Du démarrage aux vraies données à l’écran', '{start}', 'Médiane de {startRuns} démarrages à chaud'],
      ['Passage à une autre page', '{page}', 'Médiane de {pageRuns} changements, {pageMost} au plus'],
      ['Utilisation du processeur, fenêtre ouverte', '{window}', '{windowMinutes} minutes, historique activé'],
      ['Utilisation du processeur, en icône dans la zone de notification', '{tray}', '2 minutes'],
    ],
    measuredOpen: 'La mémoire utilisée était de {memoryFirst} après la première minute et de {memoryLast} après {memoryMinutes} minutes, avec un maximum de {memoryMost}. Ce qui se passe sur plusieurs jours n’a pas encore été mesuré.',

    open: 'Open source',
    openText:
      'Le code est sur GitHub sous licence MIT ou Apache 2.0, à votre choix. La plus grande partie est écrite avec des outils d’IA. Chaque modification doit réussir des tests automatiques avant d’être intégrée.',
    openLinks: [
      ['Code source', '{repo}'],
      ['Feuille de route', '{repo}/blob/main/ROADMAP.md'],
      ['Signaler un problème', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'Nouveautés de Tasklumen',
    description: 'Ce qui a changé dans chaque version de Tasklumen, le gestionnaire des tâches pour Windows qui dit pourquoi votre PC est lent.',
    heading: ['La version la plus récente est la', '{version}.'],
    lead: 'Elle a été publiée le {date}. [Téléchargez-la](/#download), ou lisez ce qui a changé dans chaque version.',
    language: 'La liste des modifications est en anglais.',
    next: 'Ce qu’apportera la prochaine version',
    nextText: 'Ces modifications sont terminées, mais aucune version à télécharger ne les contient encore.',
    version: 'Version {version}',
  },

  help: {
    title: 'Aide de Tasklumen',
    description:
      'Quel fichier télécharger, que faire en cas d’avertissement de Windows, comment mettre à jour et supprimer Tasklumen, et où signaler un problème.',
    heading: ['Quelque chose ne fonctionne pas ?', 'Commencez ici.'],
    lead: 'Si votre question n’est pas ici, [posez-la sur GitHub]({repo}/issues/new/choose). Les tickets y sont publics : n’y mettez pas de noms de fichiers ni de personnes.',
  },

  privacy: {
    title: 'Confidentialité de Tasklumen',
    description:
      'Ce que Tasklumen voit reste sur votre PC : ni compte, ni publicité, ni statistiques. Ce que l’application stocke, quand elle interroge GitHub, et ce que fait ce site.',
    heading: ['Ce que Tasklumen voit', 'reste sur votre PC.'],
    lead: 'Ni compte, ni publicité, ni statistiques d’utilisation. Cette page dit ce que l’application stocke, quand elle se connecte à Internet et ce que fait ce site.',
    app: 'L’application',
    site: 'Ce site',
    outdated:
      'Le texte anglais a changé depuis cette traduction. Tant qu’elle n’est pas à jour, c’est le [texte anglais]({repo}/blob/main/PRIVACY.md) qui fait foi.',
  },

  signing: {
    title: 'Politique de signature du code de Tasklumen',
    description: 'Les fichiers de Tasklumen n’ont pas encore de signature de code. Ce que cela signifie, et comment vérifier un téléchargement.',
    heading: ['Les fichiers de Tasklumen ne sont', 'pas encore signés.'],
    lead: 'Windows peut donc vous avertir au premier démarrage. Cette page dit ce que cela signifie et comment vérifier un téléchargement.',
  },

  missing: {
    title: 'Page introuvable',
    description: 'Cette adresse ne mène à aucune page.',
    heading: 'Il n’y a pas de page à cette adresse.',
    text: 'Elle a peut-être été déplacée. Voici les pages du site :',
    home: 'Accueil',
  },

  footer: {
    signing: 'Politique de signature du code',
    source: 'Code source',
    security: 'Signaler un problème de sécurité',
    maker: 'Créé par Solvaris : [d’autres applications, jeux et extensions](https://solvaris-website.pages.dev/)',
    support:
      'Tasklumen est gratuit. S’il vous est utile, vous pouvez le soutenir sur [Ko-fi](https://ko-fi.com/solvaris1), [Buy Me a Coffee](https://buymeacoffee.com/solvaris) ou [Patreon](https://www.patreon.com/c/Solvaris).',
    independent:
      'Tasklumen est un projet indépendant, sans lien avec Microsoft. Microsoft et Windows sont des marques du groupe Microsoft.',
  },
};
