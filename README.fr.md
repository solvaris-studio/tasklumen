<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Logo de Tasklumen"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>Un gestionnaire des tâches pour Windows qui vous dit pourquoi votre PC est lent.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Télécharger pour Windows"></a>
  <a href="https://tasklumen.pages.dev/fr/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Site web: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="Version la plus récente"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11, et Windows 10, qui n’est pas encore testé">
  <a href="#licence"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="Licence MIT ou Apache 2.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/fr/now.webp" width="800" alt="La première page : le processeur est occupé, Lanternfish Video en utilise la plus grande partie, et un bouton demande à cette application de se fermer"></p>

Tasklumen commence par la conclusion : une phrase simple sur ce qui ralentit le PC, les mesures à l’appui et ce que vous pouvez faire. Les chiffres sont à un clic. Il propose, vous décidez : il ne termine et ne modifie jamais rien de lui-même.

> **Pas encore signé.** Les programmes n’ont pas encore de signature de code : si le Contrôle intelligent des applications (Smart App Control) est activé dans votre Windows 11, Tasklumen [ne démarrera probablement pas](docs/INSTALL.md#the-first-start).

## Ce qu’il fait

- **Il dit ce qui se passe.** Une mémoire pleine, un disque qui ne suit plus, un processeur ralenti par la chaleur, une mise à jour en arrière-plan. Quand aucune cause ne ressort, il le dit.
- **Il revient en arrière.** Qu’est-ce qui a ralenti le PC il y a dix minutes, ou mardi dernier ? Il montre chaque ralentissement, avec ce que Tasklumen a dit à ce moment-là.
- **Il a toutes les pages du Gestionnaire des tâches :** processus, performances, historique des applications, applications de démarrage, utilisateurs, détails et services.
- **Il trouve le coupable** qui garde un fichier ou un dossier ouvert, ou qui utilise un port réseau.
- **Il demande avant de terminer quoi que ce soit.** « Demander la fermeture » vient en premier ; « Fin de tâche » dit ce qui sera perdu.
- **Tout reste sur votre PC.** L’historique de 30 jours est à vous : vous pouvez le désactiver ou le supprimer dans les Paramètres. Une valeur qu’il ne peut pas lire est indiquée comme manquante, jamais comme nulle, et il n’installe aucun pilote.

<p align="center">
  <img src="docs/images/fr/processes.webp" width="32%" alt="Processus, avec une barre pour la mémoire de chaque application">
  <img src="docs/images/fr/performance.webp" width="32%" alt="Performances pendant la dernière minute">
  <img src="docs/images/fr/history.webp" width="32%" alt="Ce que chaque application a utilisé ces sept derniers jours">
</p>
<p align="center"><sub>Les images montrent le mode démonstration : un PC fictif avec des applications fictives.<br><a href="https://tasklumen.pages.dev/fr/#demo">Essayer dans le navigateur</a></sub></p>

<details>
<summary><b>Tout ce qu’il sait faire d’autre</b></summary>

- **Ctrl+K** trouve une application, une page, un service ou une commande à partir d’une partie de son nom. Tout le reste de la fenêtre s’utilise aussi au clavier : Tab, les flèches et Entrée.
- **Il s’immobilise quand vous voulez lire.** Les Paramètres règlent la fréquence à laquelle les chiffres changent, ou les mettent en pause ; F5 mesure aussitôt.
- **Il reste dans la zone de notification**, si vous le voulez : l’icône montre l’occupation du processeur et s’allume quand quelque chose ralentit le PC. Un clic montre de quoi il s’agit, sans la fenêtre entière. Ctrl+Alt+Échap ouvre celle-ci. Il peut aussi démarrer avec Windows.
- **Un widget** montre la même chose au-dessus de vos autres fenêtres, si vous l’activez : petit, moyen ou grand, et là où vous le faites glisser.
- **Il répond aussi dans un terminal :** `tl why` affiche la même phrase, `tl history` ce qui a ralenti le PC auparavant, `tl ps` ce qui utilise le plus en ce moment, et `--json` donne chacune de ces réponses à un script. `tl doctor` dit ce qui peut être lu sur ce PC, pour signaler un problème, et `tl record` enregistre deux minutes sans les noms de vos applications. Voir [la ligne de commande](docs/COMMAND_LINE.md).
- **Il répond à votre assistant IA**, si vous l’autorisez : `tl mcp` connecte un assistant compatible avec le Model Context Protocol, pour que vous puissiez lui demander pourquoi le PC est lent. L’assistant ne peut que lire, et cette option est désactivée tant que vous ne l’activez pas.
- **Il enregistre une minute** pendant que le PC semble lent, si la raison n’est pas claire. Vous la sauvegardez dans un fichier pour la personne qui vous aide ; les noms de vos applications n’y figurent pas, et rien n’est envoyé.
- **Il démarre et arrête des services**, et active ou désactive les applications qui démarrent pour tous les utilisateurs, dans la copie installée pour tous. Cela passe par le service Tasklumen, facultatif, après une seule approbation de Windows, valable jusqu’à ce que vous quittiez Tasklumen.
- **Il s’ouvre avec Ctrl+Maj+Échap**, si vous le voulez : dans la copie pour tous les utilisateurs, Paramètres > Gestionnaire des tâches permet à Windows d’ouvrir Tasklumen à la place du Gestionnaire des tâches. Ctrl+Alt+Échap ne demande aucune modification de Windows.
- **Il parle anglais, hébreu, allemand, espagnol, français, portugais, russe, chinois et japonais**, selon la langue d’affichage de Windows. En hébreu, ses fenêtres se lisent de droite à gauche.

</details>

## Installer

Tasklumen est fait pour Windows 11 et pour Windows 10 22H2, x64 et ARM64. Les tests automatiques s’exécutent sur Windows 11 et sur Windows Server 2025. Personne ne l’a encore testé sur Windows 10 ; si vous l’y essayez, [dites-nous](https://github.com/solvaris-studio/tasklumen/issues) comment cela s’est passé.

**Si le Contrôle intelligent des applications (Smart App Control) est activé, Tasklumen ne démarrera probablement pas**, car les programmes n’ont pas encore de signature de code. Windows 11 ne permet pas d’exception pour un seul programme. Attendez une version signée, et ne désactivez pas la protection pour nous. Sur les autres PC, Windows affiche un avertissement au [premier démarrage](docs/INSTALL.md#the-first-start).

Téléchargez le programme d’installation ou le ZIP portable de la [version la plus récente](https://github.com/solvaris-studio/tasklumen/releases/latest). Le programme d’installation installe Tasklumen pour tous les utilisateurs, ou seulement pour vous, sans administrateur. Si vous l’acceptez, Tasklumen recherche une nouvelle version une fois par jour, et ne l’installe que si vous cliquez sur « Installer ». Le document [Installer, vérifier et supprimer](docs/INSTALL.md) explique comment [vérifier un téléchargement](docs/INSTALL.md#check-a-download) et comment [supprimer Tasklumen](docs/INSTALL.md#remove-it). Voir aussi la [politique de signature du code](CODE_SIGNING.md).

## Compiler Tasklumen

Il vous faut Windows 10 22H2 ou Windows 11 (x64 ou ARM64) et :

- [Rust](https://rustup.rs). La bonne version s’installe à la première utilisation, voir `rust-toolchain.toml`.
- Visual Studio Build Tools avec la charge de travail C++ et un SDK Windows. La compilation utilise `fxc.exe`, qui fait partie du SDK, pour compiler les shaders.

```powershell
cargo run --profile quick -p tasklumen
```

## Documentation

Ces documents, comme ceux sur l’installation et la signature, sont en anglais.

- [La ligne de commande](docs/COMMAND_LINE.md), aussi pour les scripts
- [Architecture](docs/ARCHITECTURE.md) : les parties et les règles entre elles
- [Contribuer](CONTRIBUTING.md), [sécurité](SECURITY.md) et [confidentialité](PRIVACY.md)

La plus grande partie du code est écrite avec des outils d’IA. Une seule personne décide de ce qui est intégré et en répond. Chaque modification doit réussir des tests automatiques avant d’être intégrée.

## Licence

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à votre choix. `vendor/` contient des copies modifiées de deux crates de GPUI Fast, de Longbridge et Zed Industries, sous Apache-2.0 avec de petites parties sous MIT ; voir [vendor/README.md](vendor/README.md).

Tasklumen est un projet indépendant, sans lien avec Microsoft. Microsoft et Windows sont des marques du groupe Microsoft.

<!-- solvaris-links:start -->

---

<p align="center">
  <b>Créé par Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">D’autres applications, jeux et extensions</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  Ce projet est gratuit. S’il vous est utile, vous pouvez soutenir son développement :
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
