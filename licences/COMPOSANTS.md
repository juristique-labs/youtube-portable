# Third-party components / Composants tiers

**YouTube Portable 1.0.4** · [English](../README.md) · [Français](../README.fr.md)

## Installation

The Windows installer and portable ZIP both omit all four tools. Select the component installation button to retrieve the following files from the vendors. To work offline, select a local folder containing the three original downloads listed below or all four extracted executables. Use a writable directory and a regular Windows account. The application checks each component against its embedded manifest. A separate local copy of components.json documents these checks.

Les deux paquets Windows excluent les quatre outils. Cliquez sur « Télécharger et installer les composants » pour les obtenir auprès de leurs distributeurs. Hors connexion, choisissez un dossier contenant les trois téléchargements d’origine ci-dessous ou les quatre exécutables extraits. Utilisez un dossier accessible en écriture et un compte Windows ordinaire. Le manifeste intégré fixe les empreintes des fichiers et des exécutables. Le fichier components.json en donne une copie consultable.

| Component / Composant | Download / Téléchargement | SHA-256 |
| --- | --- | --- |
| yt-dlp 2026.11.23 | [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp.exe) | `622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c` |
| FFmpeg + FFprobe 9.1 | [Gyan Essentials x64 ZIP](https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip) | `b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd` |
| Deno 2.9.8 | [Deno Windows x64 ZIP](https://github.com/denoland/deno/releases/download/v2.9.8/deno-x86_64-pc-windows-msvc.zip) | `cba84b26e0df5ae7f74fc66b86a95b866872a86292ebd84fa1e959927edd93bf` |

From the folder containing the downloads, compare the output to the table. If it differs, obtain the correct artifact from the publisher. Only use versions accepted by the application.

Depuis le dossier des téléchargements, comparez le résultat avec le tableau. En cas d’écart, récupérez le fichier correspondant chez l’éditeur. Utilisez uniquement les versions acceptées par le programme.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\yt-dlp.exe, .\ffmpeg-9.1-essentials_build.zip, .\deno-x86_64-pc-windows-msvc.zip
```

## Licenses / Licences

The application launches each tool as a separate process. The project’s Apache-2.0 license covers its original work. The upstream terms apply to each tool and its bundled components. These links document installation and provenance. Any future distribution of the binaries requires a review of the exact builds, copyright notices and access to their complete corresponding source.

L’application exécute ces outils dans des processus séparés. Apache-2.0 couvre les contributions originales au projet. Chaque outil et ses composants intégrés gardent leurs propres licences. Avant toute redistribution publique, vérifier les versions exactes, leurs mentions et l’accès à l’intégralité des sources correspondantes.

| Component / Composant | Role / Fonction | Terms and source / Conditions et sources |
| --- | --- | --- |
| yt-dlp | Video analysis and downloads / Analyse et téléchargement | The main source uses the Unlicense. The official Windows executable includes GPLv3+ components. Le code principal est sous Unlicense et l’exécutable Windows est sous GPLv3 ou ultérieure. [Licensing](https://github.com/yt-dlp/yt-dlp#licensing) · [2026.11.23](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.11.23) · [Third-party notices](https://github.com/yt-dlp/yt-dlp/blob/2026.11.23/THIRD_PARTY_LICENSES.txt) |
| FFmpeg, FFprobe | Muxing, conversion and stream inspection / Assemblage, conversion et inspection des flux | Gyan Essentials 9.1, GPLv3. [Gyan builds](https://www.gyan.dev/ffmpeg/builds/) · [FFmpeg download page](https://ffmpeg.org/download.html#build-windows) · [FFmpeg source](https://github.com/FFmpeg/FFmpeg/commit/74e4393595) · [Legal terms](https://ffmpeg.org/legal.html) |
| Deno | Local JavaScript runtime / Moteur JavaScript local | MIT, with separate terms for V8 and other components. V8 et les autres composants ont leurs propres conditions. [Deno 2.9.8](https://github.com/denoland/deno/blob/v2.9.8/LICENSE.md) · [V8](https://github.com/v8/v8/blob/main/LICENSE) |
| Rust | Windows GUI and processing / Interface Windows et traitements | [Rust and standard library](https://github.com/rust-lang/rust/tree/1.100.1/LICENSES) · [Dependency notices / Notices des dépendances](RUST-DEPENDENCIES.txt) · [License policy / Configuration](../about.toml) |
| Fonts / Polices | Embedded egui fonts / Polices intégrées à egui | [Hack](fonts/Hack-Regular.txt) · [egui icons](fonts/egui-icons.txt) · [Emoji Icon Font](fonts/emoji-icon-font-mit-license.txt) · [Noto Emoji (OFL)](fonts/OFL.txt) · [Ubuntu Light (UFL)](fonts/UFL.txt) |

The Rust notices reflect the selected Windows target and the scope in `about.toml`. Review additional targets, build dependencies and the licenses for new or modified assets before releasing a binary.

Les notices Rust couvrent la cible Windows et le périmètre défini dans `about.toml`. Avant une diffusion binaire, contrôlez également les dépendances de compilation, les autres cibles éventuelles et les licences des ressources ajoutées ou modifiées.


## Windows 1.0.4 · Windows package notices / Mentions des paquets

- Noto Sans CJK SC Regular, unmodified / sans modification. [Noto CJK](https://github.com/notofonts/noto-cjk/tree/main/Sans/OTF/SimplifiedChinese) · [SIL OFL 1.1](fonts/Noto-CJK-OFL.txt). SHA-256 `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`.
- [NSIS 3.11](https://nsis.sourceforge.io/License), zlib/libpng installer with zlib compression. Licence incluse dans les distributions Windows : NSIS-COPYING.txt.
- yt-dlp public RSA verification key / clé publique RSA de vérification, format BCRYPT_RSAPUBLIC_BLOB, [yt-dlp public key](https://github.com/yt-dlp/yt-dlp/blob/master/public.key). This key authenticates checksum lists. Elle authentifie les listes de sommes de contrôle.
- The four tools run independently by command line and exchange files and standard streams with the application. No tool code is linked into the GUI. A copy of the complete installed folder could redistribute these tools. Share only the original installer or portable ZIP.
- Les quatre outils communiquent avec l’application par ligne de commande, fichiers et flux standard. Aucun de ces outils n’est lié au binaire Rust. Une copie du dossier après installation peut redistribuer ces outils. Partagez uniquement les paquets d’origine.

Use only material you are allowed to download and comply with the YouTube terms. This independent project is unaffiliated with YouTube and Google.

Respectez les conditions de YouTube et les droits des titulaires des contenus. Ce projet indépendant, sans affiliation avec YouTube ou Google, est réservé aux téléchargements autorisés.
