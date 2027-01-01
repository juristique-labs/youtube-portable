# Third-party components / Composants tiers

**YouTube Portable 1.0.3** · [English](../README.md) · [Français](../README.fr.md)

## Installation

The source ZIP requires a separate installation of these four tools. Both Windows packages include them. The links point to the distributors of the versions used for verification. Check the SHA-256 of each download **before extracting or running it**. Each archive hash covers the original ZIP.

1. Choose a writable folder for the program. Create `outils` beside `telechargeur-youtube.exe`.
2. Copy `yt-dlp.exe` there. Extract `ffmpeg.exe` and `ffprobe.exe` from the **bin** directory in the Gyan Essentials ZIP and `deno.exe` from the Deno ZIP into the same `outils` folder.
3. Keep the four files at that level. Remove extra parent folders when extracting. Run the application as a regular user.

## Installation FR

Le ZIP source nécessite l’installation séparée des outils. Les deux distributions Windows les incluent. Les liens correspondent aux versions de référence contrôlées. Vérifiez le SHA-256 de chaque téléchargement **avant l’extraction ou l’exécution**. Pour une archive, l’empreinte porte sur le ZIP d’origine.

1. Choisissez un dossier accessible en écriture et créez `outils` à côté de `telechargeur-youtube.exe`.
2. Copiez-y `yt-dlp.exe`. Extrayez `ffmpeg.exe` et `ffprobe.exe` du dossier **bin** de Gyan Essentials, puis `deno.exe` du ZIP de Deno. Placez les quatre fichiers directement dans `outils`.
3. Ouvrez l’application avec votre compte Windows habituel.

| Component / Composant | Download / Téléchargement | SHA-256 |
| --- | --- | --- |
| yt-dlp 2026.11.23 | [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp.exe) | `622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c` |
| FFmpeg + FFprobe 9.1 | [Gyan Essentials x64 ZIP](https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip) | `b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd` |
| Deno 2.9.8 | [Deno Windows x64 ZIP](https://github.com/denoland/deno/releases/download/v2.9.8/deno-x86_64-pc-windows-msvc.zip) | `cba84b26e0df5ae7f74fc66b86a95b866872a86292ebd84fa1e959927edd93bf` |

From the folder containing the downloads, compare the output to the table. If it differs, obtain the correct artifact from the publisher. For newer releases use the checksum for the exact release and asset.

Depuis le dossier des téléchargements, comparez le résultat avec le tableau. En cas d’écart, récupérez le fichier correspondant chez l’éditeur. Pour une version plus récente, consultez l’empreinte du fichier et de la version concernés.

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


## Windows 1.0.3 · Private validation / Validation privée

- Noto Sans CJK SC Regular, unmodified / sans modification. [Noto CJK](https://github.com/notofonts/noto-cjk/tree/main/Sans/OTF/SimplifiedChinese) · [SIL OFL 1.1](fonts/Noto-CJK-OFL.txt). SHA-256 `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`.
- [NSIS 3.11](https://nsis.sourceforge.io/License), zlib/libpng installer with zlib compression. Licence incluse dans les distributions Windows : NSIS-COPYING.txt.
- FFmpeg and FFprobe use the same GPLv3 build. The Windows yt-dlp executable includes GPLv3+ components. Deno uses MIT and incorporates V8 and third-party code. See the accompanying notices. [GPLv3 §6](https://www.gnu.org/licenses/gpl-3.0.html#section6).
- Usage local de validation. Avant de mettre les binaires en ligne, fournir l’accès aux sources correspondantes complètes, y compris les bibliothèques liées et les scripts de construction. Les seuls liens vers les projets ne garantissent pas cette correspondance.
- Local testing only. Before public redistribution, provide access to complete corresponding source including linked libraries and build scripts. The links above alone do not establish completeness.
