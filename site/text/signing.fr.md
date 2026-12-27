## Politique de signature du code {#code-signing-policy}

Les fichiers ne sont pas encore signés avec un certificat de signature de code, donc Windows peut afficher un avertissement à leur sujet. Tant qu’une version n’annonce pas le contraire, aucun fichier de Tasklumen ne porte de signature de code. Cette page changera le jour où ce ne sera plus vrai.

Nous avons fait une demande auprès de la [SignPath Foundation](https://signpath.org), qui signe gratuitement des logiciels open source.

Ce que Windows peut afficher, et ce que nous vous demandons de ne pas désactiver, se trouve sous [Avant le premier démarrage](/#first-start).

## Vérifier un téléchargement {#check-a-download}

Vous pouvez vérifier que vous avez bien le fichier que nous avons publié. Comparez son SHA-256 à celui de la [page d’accueil](/#check) ou à celui du fichier `SHA256SUMS.txt`, à côté du téléchargement sur la page des versions :

```
Get-FileHash .\tasklumen-setup-x64.exe
```

GitHub construit chaque programme à partir du code source public et garde une trace de la source de chaque fichier. Avec la ligne de commande de GitHub, vous pouvez la consulter :

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

Ces deux vérifications montrent d’où vient le fichier. Elles ne prouvent pas qu’un programme est inoffensif. [Le code source est public]({repo}).

## Ce que les programmes envoient {#what-the-programs-send}

Rien sans votre accord. Les détails se trouvent sur la page [Confidentialité](/privacy/).
