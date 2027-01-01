# YouTube Portable — règles du projet

## Périmètre

Le dépôt de référence est `juristique-labs/youtube-portable`. Sa racine est le dossier qui contient `Cargo.toml`, `Cargo.lock` et `src/`. Vérifier `git rev-parse --show-toplevel` et `git status --short --branch` avant de travailler. Respecter les autorisations du propriétaire et les modifications locales. Les copies d’archive servent uniquement de référence historique. Garder les caches, les outils privés et les rapports détaillés hors du contenu publié.

## Changements et sécurité

- Préserver l’interface en français, anglais, espagnol et chinois simplifié, le fonctionnement portable sans droits administrateur et la prise en charge de Windows 10 et 11 x64. Pour tout nouveau libellé, fournir les quatre traductions et vérifier leur affichage à la largeur minimale. Limiter les dépendances et traiter les opérations longues hors de la boucle graphique.
- Accepter uniquement des adresses YouTube HTTPS individuelles validées. Lancer les exécutables avec des arguments séparés et un chemin explicite. Protéger les fichiers existants, l’annulation de l’arbre de processus et le nettoyage des dossiers temporaires.
- Exclure les secrets, cookies, préférences, chemins privés et liens personnels des sources, journaux et messages Git. Utiliser des exemples fictifs hors ligne et des médias explicitement autorisés pour les tests réseau.
- Respecter les conditions de YouTube et les droits des titulaires des contenus. Préserver les mentions d’indépendance dans les quatre README.

## Vérification

Depuis la racine, suivre [la procédure Windows](README.fr.md#compiler-sous-windows) et [les conditions des tests](CONTRIBUTING.md#contribuer).

```powershell
$target = 'x86_64-pc-windows-gnullvm'
cargo fmt --all -- --check
cargo clippy --locked --all-targets --target $target -- -D warnings
cargo test --locked --target $target
cargo build --release --locked --target $target
cargo audit
```

Conserver `Cargo.lock`. Pour toute modification des dépendances, examiner les nouvelles licences, régénérer les notices et contrôler les polices. Le code original relève d’Apache-2.0, avec `Copyright (c) 2026 Pascal FROMAGER`. Respecter les licences des tiers.

## Identité et droits

Pour les futurs développements, harmoniser les README, NOTICE, Cargo et l’interface avec la mention suivante.

```text
Copyright (c) 2026 Pascal FROMAGER
Published under the Juristique® brand
Developed within Juristique Labs
Licensed under the Apache License, Version 2.0
```

Pascal FROMAGER conserve en nom propre les droits sur le code original. La publication sous la marque [Juristique®](https://www.juristique.org) et le développement au sein de [Juristique Labs](https://github.com/juristique-labs) n’emportent aucune cession de droits. Préserver la licence Apache 2.0 et les mentions des tiers.

## Git et publications

- Git est le référentiel principal des sources et de leur historique. La version 1.0.1, identifiée par le tag local `v1.0.1`, est la première référence publique. Ne jamais importer les anciennes archives Dropbox dans Git.
- Enregistrer les évolutions intermédiaires dans des commits ciblés. Pour chaque version livrée, vérifier que le tag annoté `vX.Y.Z`, la version de `Cargo.toml` et la première entrée de `CHANGELOG.md` correspondent. Valider le commit avant de créer le tag. Toute publication GitHub ou tout push, y compris de tags, exige l’autorisation explicite de Pascal.

- Préparer des changements ciblés. Vérifier le diff, le contenu de l’index, les fichiers ignorés et la confidentialité de l’identité Git. Préserver les travaux existants. Obtenir l’autorisation explicite de Pascal avant toute réécriture d’historique, publication ou envoi vers un dépôt distant.
- Pour chaque nouvelle livraison, incrémenter la version `X.Y.Z` dans le manifeste, le journal et les documents de livraison. L’interface lit la version de Cargo. Utiliser un tag `vX.Y.Z` et des noms de fichiers versionnés. Les corrections documentaires préparatoires gardent la version en cours.
- Avant chaque release, recompiler et tester une copie propre avec le verrou, vérifier les avis RustSec, les empreintes des fichiers et toutes les notices. La première publication porte sur les sources. Toute distribution des outils tiers exige une validation préalable des obligations associées à leurs versions exactes.

## Depuis la version 1.0.4

Contrôler le contenu du ZIP et de l’installation extraite. Exclure les quatre exécutables tiers et leurs archives. Vérifier les sources, les signatures disponibles et les empreintes des archives et fichiers avant toute évolution de components.json. Conserver le consentement au téléchargement et le parcours hors ligne.
