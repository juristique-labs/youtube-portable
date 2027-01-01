# Contributing to YouTube Portable

[Français](#contribuer) · [Build instructions](README.md#build-from-source-on-windows)

Check existing issues before opening a new one. Report the application version, Windows version, selected profile, expected result and minimal reproduction steps. Use fictional examples or material you may share. Remove personal addresses, local paths, private URLs, cookies, credentials and signed media links from logs and screenshots.

For a change, start a focused branch from the current `main` branch. Provide French, English, Spanish and Simplified Chinese text for the Windows interface, including error messages. Explain the problem, the fix and the checks you ran in your pull request. Update both README files for user-facing changes. Include a regression test when it protects against the reported issue. Contributions are submitted under [Apache-2.0](LICENSE) unless expressly agreed otherwise. Retain the copyright and license of any third-party source or asset.

## Tests

Use the Windows toolchain described in the README. Run these checks from the directory containing `Cargo.toml`. The six default tests cover clipboard input, the URL allowlist, stream selection, checksum handling, file naming and progress. They need no YouTube connection.

```powershell
$target = 'x86_64-pc-windows-gnullvm'
cargo fmt --all -- --check
cargo clippy --locked --all-targets --target $target -- -D warnings
cargo test --locked --target $target
cargo build --release --locked --target $target
```

Install [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) and [cargo-about](https://github.com/EmbarkStudios/cargo-about) separately for dependency reviews. Run `cargo audit`, then `cargo about generate --locked --format json -o target/third-party.json`. Inspect the selected licenses in `about.toml`, preserve required attribution and update [the Windows notices](licences/RUST-DEPENDENCIES.txt) and [font notices](licences/fonts) when the dependency graph changes. The JSON is a local working file that can include local paths.

### Optional integration tests

Three tests are ignored by default. Choose only public videos you control or have permission to use for these operations. The two URL values are passed to YouTube during the relevant tests. Use session variables and omit identifying details from reports.

| Test | Requirements and side effects |
| --- | --- |
| `probes_a_long_replay_and_a_regular_video_without_downloading` | Two authorized URLs. The replay must exceed 3 hours, with 1080p MP4 and audio. The other video must have a title and streams. Fetches metadata and thumbnails. |
| `youtube_downloads_and_checks_all_four_formats` | A short authorized video with a thumbnail, sound and 480p MP4 and WebM streams. Downloads to a temporary directory, tests all four outputs and inspects the streams with FFprobe. |
| `cancellation_and_official_update` | GitHub access plus FFmpeg. Checks yt-dlp replacement in a temporary directory and interrupts a synthetic FFmpeg video stream. |

Use the [helper installation guide](licences/COMPOSANTS.md#installation) for the four tools. Set the tools path to the folder containing the executables. The example uses a local `outils` folder at the repository root. Start a fresh PowerShell session for the tests if desired.

```powershell
$target = 'x86_64-pc-windows-gnullvm'
$env:YOUTUBE_TEST_TOOLS = (Resolve-Path .\outils).Path
$env:YOUTUBE_TEST_REPLAY_URL = Read-Host 'Authorized replay URL'
$env:YOUTUBE_TEST_VIDEO_URL = Read-Host 'Authorized test video URL'
cargo test --locked --target $target -- --ignored --nocapture --test-threads=1
```

Run a single integration test by placing its name between `--target $target` and `--`. For example, the following check uses only the tools directory and GitHub.

```powershell
cargo test --locked --target $target cancellation_and_official_update -- --ignored --nocapture
```

## Contribuer

[Instructions de compilation](README.fr.md#compiler-sous-windows)

Consultez les signalements existants avant d’ouvrir un ticket. Précisez la version de l’application, la version de Windows, le format choisi, le résultat attendu et les étapes de reproduction. Utilisez des exemples fictifs ou des contenus que vous êtes autorisé à partager. Masquez les adresses personnelles, chemins locaux, URL privées ou signées, cookies et identifiants dans les journaux et captures.

Créez une branche dédiée à partir de `main`. Conservez l’interface en français, anglais, espagnol et chinois simplifié, messages d’erreur compris et décrivez le problème, la correction et les contrôles réalisés dans votre demande d’intégration. Actualisez les deux README si le comportement visible change. Ajoutez un test de régression adapté à l’anomalie. Sauf accord exprès différent, les contributions sont soumises sous [licence Apache-2.0](LICENSE). Conservez les mentions et licences des tiers.

### Vérifications sous Windows

Suivez les instructions du README français, puis lancez les [commandes de contrôle](#tests) à la racine. Les six tests par défaut couvrent le collage, les URL, les formats, les empreintes, les conflits de noms et la progression. Ils fonctionnent hors ligne après récupération des dépendances.

Pour un changement de dépendances, installez séparément [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) et [cargo-about](https://github.com/EmbarkStudios/cargo-about). Contrôlez `cargo audit` et `cargo about generate --locked --format json -o target/third-party.json`. Vérifiez le périmètre de `about.toml` et actualisez les notices Rust et celles des polices. Le JSON d’analyse reste local car il peut contenir des chemins de compilation.

### Essais facultatifs

Les trois tests ignorés par défaut utilisent le dossier absolu `YOUTUBE_TEST_TOOLS` contenant les [quatre exécutables](licences/COMPOSANTS.md#installation-fr). Les commandes PowerShell de la [section anglaise](#optional-integration-tests) s’appliquent aux deux langues.

- **Analyse des métadonnées**. `YOUTUBE_TEST_REPLAY_URL` désigne un replay autorisé de plus de trois heures en 1080p MP4 avec son. `YOUTUBE_TEST_VIDEO_URL` désigne une autre vidéo publique autorisée. Le test interroge YouTube et récupère les miniatures.
- **Quatre formats**. Choisissez pour `YOUTUBE_TEST_VIDEO_URL` une courte vidéo dont le téléchargement est autorisé, avec une miniature, du son et les formats MP4 et WebM en 480p. L’essai télécharge et convertit les flux dans un dossier temporaire, puis FFprobe contrôle les fichiers.
- **Annulation et mise à jour**. Ce test utilise GitHub, une copie temporaire de yt-dlp et un flux synthétique créé par FFmpeg. Il suffit de définir `YOUTUBE_TEST_TOOLS` pour l’exécuter seul.

Les conditions d’accès et les flux disponibles sur YouTube peuvent évoluer. Indiquez la date, les versions et le résultat des essais en évitant les données privées.



## Windows packages / Distribution Windows

For local packaging, use PowerShell 7, NSIS 3.11 and a fresh staging directory. From the repository root, after building the release, run the following command with absolute paths in the four variables. `$tools` holds the verified tools, `$notices` their corresponding notice files, and `$nsis` the directory containing makensis.exe. `$stage` must not exist yet.

Après compilation, exécutez cette commande depuis la racine du dépôt. Définissez les quatre chemins absolus pour les outils vérifiés, leurs mentions, le dossier NSIS et une destination de préparation neuve. Pour les essais privés, vérifiez l’archive extraite et l’installation fichier par fichier, puis contrôlez la mise à jour et la désinstallation. Ne déposez aucun binaire dans Git.

```powershell
./packaging/build.ps1 -Staging $stage -Binary "$PWD/target/x86_64-pc-windows-gnullvm/release/telechargeur-youtube.exe" -Tools $tools -Notices $notices -NSIS $nsis
```

Prepare complete corresponding source and verify all bundled notices before distributing helper binaries. See [component terms](licences/COMPOSANTS.md).
