# YouTube Portable

[English](README.md) · [Español](README.es.md) · [简体中文](README.zh-CN.md) · [Contribuer](https://github.com/juristique-labs/youtube-portable/blob/v1.0.6/CONTRIBUTING.md#contribuer) · [Composants tiers](licences/COMPOSANTS.md#installation-fr)

YouTube Portable 1.0.6 est une application Windows x64 en français, anglais, espagnol et chinois simplifié qui permet d’enregistrer des vidéos YouTube individuelles dont le téléchargement est autorisé. Le projet est publié sous la marque [Juristique®](https://www.juristique.org) et développé au sein de [Juristique Labs](https://github.com/juristique-labs).

Cette application indépendante et non officielle est développée sans affiliation avec YouTube ou Google et sans leur approbation. Réservez son usage aux contenus dont le téléchargement respecte les [conditions d’utilisation de YouTube](https://www.youtube.com/static?gl=FR&template=terms), le droit applicable et les autorisations des titulaires des droits. L’accès public à une vidéo ne suffit pas à autoriser son téléchargement.

## Télécharger pour Windows 10 et 11 · 64 bits

**Paquets Windows · révision d’emballage r1.** [Sources des outils et références de compilation](licences/SOURCES.md) · [Notices des composants](licences/COMPOSANTS.md).

Choisissez un seul paquet. Les deux incluent yt-dlp, FFmpeg, FFprobe et Deno. Le ZIP des sources ne contient pas ces programmes.

- **Installation recommandée** — ouvrez `YouTube-Portable-1.0.6-r1-Setup-x64.exe`. Choisissez la langue et, si vous le souhaitez, le raccourci Bureau. Lancez **YouTube Portable** depuis Démarrer. Pour une mise à jour, fermez le logiciel et relancez l’installateur. Les préférences sont conservées. Pour le retirer, utilisez les paramètres Applications de Windows.
- **Version portable** — faites un clic droit sur `YouTube-Portable-1.0.6-r1-Portable-x64.zip` et choisissez **Extraire tout**. Ouvrez ensuite `YouTube-Portable.exe`. Déplacez le dossier entier, y compris `outils`, si vous changez d’emplacement.

## Premier lancement

Collez votre lien dès l’ouverture. La vérification locale se déroule en arrière-plan, sans téléchargement. Quand les quatre outils sont valides, choisissez **Analyser**. MP4 est sélectionné par défaut. La connexion Internet est nécessaire pour consulter et enregistrer une vidéo en ligne.

En cas de fichier absent ou endommagé, fermez les autres instances. Dans la maintenance, choisissez le dossier `outils` d’une copie saine ou autorisez la récupération des fichiers officiels. Après réparation, cliquez sur **Continuer vers les téléchargements**. Une mise à niveau par l’installateur conserve l’ancien dossier `outils` à côté du nouveau dans une sauvegarde portant le suffixe `.previous-tools`. Conservez-la si elle contient des fichiers personnels. Pour actualiser yt-dlp, importez le dossier contenant yt-dlp.exe, SHA2-256SUMS et SHA2-256SUMS.sig de la même [version officielle](https://github.com/yt-dlp/yt-dlp/releases).

## Fonctionnalités

- Collez une adresse et consultez le titre, la miniature et la durée. Choisissez une résolution disponible entre 480p et 4K.
- Téléchargez en MP4 ou WebM, extrayez le son en MP3 ou encodez en H.264 et AAC pour DaVinci Resolve Studio.
- Suivez la progression, le débit et le temps restant pour le flux en cours. Vous pouvez annuler le traitement.
- Choisissez le dossier de destination, mémorisez vos préférences et importez les mises à jour signées de yt-dlp.

## Compiler sous Windows

Ces étapes concernent la compilation depuis les sources. Dans ce cas, installez les quatre outils séparément. Prévoyez Windows 10 ou 11 x64, un pilote graphique prenant en charge OpenGL, un dossier accessible en écriture et une connexion Internet pour les opérations en ligne.

1. Installez [Rust avec rustup](https://rustup.rs/) et téléchargez [LLVM-MinGW UCRT x86_64](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261202). Extrayez LLVM-MinGW dans un chemin sans accents, puis ajoutez son sous-dossier `bin` au `PATH` de la session.
2. Ouvrez PowerShell à la racine du dépôt, dans le dossier contenant `Cargo.toml`. Le fichier `rust-toolchain.toml` sélectionne Rust 1.100.1 et la cible Windows GNU LLVM. Cargo récupère les dépendances lors de la première compilation.
3. Compilez et lancez les tests locaux.

```powershell
$target = 'x86_64-pc-windows-gnullvm'
rustup target add $target
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = (Get-Command x86_64-w64-mingw32-clang.exe).Source
cargo build --release --locked --target $target
cargo test --locked --target $target
```

4. Pour une compilation personnelle, préparez ces fichiers dans le dossier de sortie selon [le catalogue](components.json).

```text
telechargeur-youtube.exe
outils/
    yt-dlp.exe
    ffmpeg.exe
    ffprobe.exe
    deno.exe
```

Pour déplacer l’application, conservez le dossier `outils` à côté de l’exécutable. L’interface Rust lance ces programmes directement. Le binaire autonome de yt-dlp embarque son interpréteur Python. Deno assure l’exécution JavaScript. L’utilisation est possible sans droits administrateur et sans installation système de Python.

## Utilisation

1. Ouvrez `YouTube-Portable.exe`. Collez une adresse avec **Ctrl+V**, **Maj+Inser**, le menu **Coller** du clic droit dans le champ ou le bouton **Coller**. Cliquez sur **Analyser**.
2. Gardez **MP4** pour télécharger sans réencoder la vidéo. Choisissez une résolution active ou laissez l’application retenir la meilleure résolution disponible. Les choix dépendent des flux disponibles pour cette vidéo. Pour une vidéo verticale, la résolution correspond au côté court. Le menu **Format** propose aussi **WebM**, qui conserve le flux vidéo d’origine. Le profil **MP4 · DaVinci Resolve** réencode en H.264 8 bits 4:2:0 et AAC. **MP3** extrait le son seul.
3. Le dossier proposé est le **Bureau Windows**. Cliquez sur **Choisir…** pour le modifier, puis sur **Télécharger en MP4** pour démarrer. Les noms en double reçoivent un suffixe. **Annuler** interrompt le traitement et nettoie le dossier temporaire.

Le sélecteur en haut à droite permet de passer du **Français** à **English**. Le dossier, la langue et la résolution sont mémorisés dans `preferences.json` à côté de l’exécutable. Chaque lancement commence en MP4, même si vous aviez sélectionné un autre format lors de la session précédente. L’analyse transmet l’identifiant de la vidéo à YouTube pour récupérer ses caractéristiques et sa miniature.  Les playlists, les directs en cours et les vidéos exigeant une connexion sortent du périmètre pris en charge.

Voir la [procédure de création des deux paquets Windows](https://github.com/juristique-labs/youtube-portable/blob/v1.0.6/CONTRIBUTING.md#windows-packages--distribution-windows).

## Tests et contributions

Les tests par défaut s’exécutent localement. Des tests facultatifs nécessitent des outils externes ou un accès au réseau. Le [guide de contribution](https://github.com/juristique-labs/youtube-portable/blob/v1.0.6/CONTRIBUTING.md#contribuer) décrit leurs conditions, le signalement des anomalies, les contrôles de qualité et la proposition de modifications.

## Licence

```text
Copyright (c) 2026 Pascal FROMAGER
Published under the Juristique® brand
Developed within Juristique Labs
Licensed under the Apache License, Version 2.0
```

Pascal FROMAGER est titulaire en nom propre des droits sur le code original du projet, publié sous [licence Apache 2.0](LICENSE). Les composants tiers conservent leurs licences et leurs mentions de copyright respectives. Consultez [NOTICE](NOTICE), les [notices Rust](licences/RUST-DEPENDENCIES.txt) et la [documentation des composants](licences/COMPOSANTS.md).
