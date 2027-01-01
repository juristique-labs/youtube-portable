# YouTube Portable 1.0.6 — Composants / Components

**Validation interne uniquement · Internal testing only · Solo pruebas internas · 仅供内部测试**

Les quatre exécutables sont déjà dans le dossier `outils`. Conservez ce dossier avec le programme. Au premier lancement, aucune installation séparée n'est nécessaire. En cas d'erreur, choisissez la réparation locale avec les exécutables ou téléchargements de référence, ou autorisez un nouveau téléchargement. Les versions et empreintes de contrôle sont fixées à la compilation. [components.json](../components.json) est leur copie lisible.

All four tools are included in `outils`. Keep that folder alongside the application. No separate installation is required for initial use. For repair, select the official local files or approve the download. The application uses the embedded catalogue.

Los cuatro programas se incluyen en `outils`. Mantenga esa carpeta junto a la aplicación. Para reparar, seleccione los archivos oficiales locales o autorice la descarga.

四个工具已包含在 `outils` 文件夹中。请将该文件夹与主程序放在一起。修复时可选择本地官方文件，或授权下载。

## Distributions Windows x64 / Windows x64 distributions

Les fichiers tiers sont des programmes autonomes non modifiés. Le code original de YouTube Portable est sous [Apache 2.0](../LICENSE). Les outils s'exécutent séparément par ligne de commande et communiquent par fichiers et flux standard. Ils conservent leurs licences. The original Rust application is licensed separately. Third-party programs are supplied as independent, unmodified executables, each under its own terms.

| Programme / Program | Distribution | Fonction / Purpose | Licence / License |
|---|---|---|---|
| yt-dlp.exe | yt-dlp 2026.11.23 | Analyse et téléchargement / Analyse and download | GPL-3.0-or-later |
| ffmpeg.exe | Gyan Essentials 9.1 | Assemblage et conversion / Muxing and conversion | GPLv3 |
| ffprobe.exe | Gyan Essentials 9.1 | Contrôle des flux / Stream inspection | GPLv3 |
| deno.exe | Deno Land 2.9.8 | Moteur JavaScript local / Local JavaScript runtime | MIT + V8, TypeScript et tiers / third parties |

SHA-256 des fichiers dans `outils` / SHA-256 of the bundled executables:

```text
622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c  yt-dlp.exe
ed8f66cb877087a96f5bbb40a2944f0e764f2ad8870d5cb647360d912e62bc07  ffmpeg.exe
df0199f606faa88e9ad192732a7c3987acfb647663534c297772e17730611a08  ffprobe.exe
924397800533d3eb0ed0c889b20ad70e18b970d93acd8135bc043f425e528266  deno.exe
```

Téléchargements de référence / Reference downloads:

- [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp.exe) · SHA-256 622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c
- [ffmpeg-9.1-essentials_build.zip](https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip) · SHA-256 b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd
- [deno-x86_64-pc-windows-msvc.zip](https://github.com/denoland/deno/releases/download/v2.9.8/deno-x86_64-pc-windows-msvc.zip) · SHA-256 cba84b26e0df5ae7f74fc66b86a95b866872a86292ebd84fa1e959927edd93bf

Vérification depuis le dossier de l'application / Check from the application folder:

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\outils\yt-dlp.exe, .\outils\ffmpeg.exe, .\outils\ffprobe.exe, .\outils\deno.exe | Format-List Path,Hash
```

## Licences et provenance / Licensing and provenance

- **yt-dlp** · [Code principal](tiers/yt-dlp-LICENSE.txt) sous Unlicense. Le paquet Windows PyInstaller relève de la [GPLv3](tiers/GPL-3.0.txt) ou ultérieure. Voir [mentions des dépendances](tiers/yt-dlp-THIRD_PARTY_LICENSES.txt), [version](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.11.23), [recette Windows](https://github.com/yt-dlp/yt-dlp/blob/2026.11.23/.github/workflows/build.yml) et [exigences](https://github.com/yt-dlp/yt-dlp/tree/2026.11.23/bundle/requirements). The source project's license alone does not cover this bundled executable.
- **FFmpeg / FFprobe** · Build statique Gyan Essentials. [Notice, configuration et composants](tiers/ffmpeg-Gyan-README.txt), [GPLv3](tiers/GPL-3.0.txt), [licences FFmpeg](tiers/ffmpeg-LICENSE.md), [GPLv2](tiers/ffmpeg-COPYING.GPLv2.txt), [LGPLv2.1](tiers/ffmpeg-COPYING.LGPLv2.1.txt), [LGPLv3](tiers/ffmpeg-COPYING.LGPLv3.txt). [Source FFmpeg](https://github.com/FFmpeg/FFmpeg/commit/74e4393595cf2b5857f0da925c4e0dd74ea306e5) · [Gyan](https://www.gyan.dev/ffmpeg/builds/). The license of the selected build depends on its enabled components.
- **Deno** · [MIT](tiers/deno-LICENSE.md), [source](https://github.com/denoland/deno/tree/v2.9.8). [V8](tiers/deno-v8-LICENSE.txt) 15.0.245.2 : [V8](tiers/deno-v8-LICENSE.v8.txt), [Strongtalk](tiers/deno-v8-LICENSE.strongtalk.txt), [fdlibm](tiers/deno-v8-LICENSE.fdlibm.txt). [TypeScript](https://github.com/microsoft/TypeScript/tree/v6.0.3) 6.0.3 : [copyright Microsoft](tiers/deno-typescript-NOTICE.txt), [Apache 2.0](tiers/deno-typescript-LICENSE.txt), [mentions tierces](tiers/deno-typescript-ThirdPartyNoticeText.txt).
- **Rust, LLVM, MinGW-w64** · [Dépendances / Dependencies](RUST-DEPENDENCIES.txt) · [Bibliothèques d'exécution / Runtime](runtime/README.md).
- **Polices / Fonts** · [Hack](fonts/Hack-Regular.txt), [egui icons](fonts/egui-icons.txt), [Emoji Icon Font](fonts/emoji-icon-font-mit-license.txt), [Noto Emoji](fonts/OFL.txt), [Ubuntu Light](fonts/UFL.txt), [Noto Sans CJK SC Regular](fonts/Noto-CJK-OFL.txt), version intégrée sans modification.
- Noto Sans CJK SC Regular, unmodified / sans modification. [Noto CJK](https://github.com/notofonts/noto-cjk/tree/main/Sans/OTF/SimplifiedChinese) · [SIL OFL 1.1](fonts/Noto-CJK-OFL.txt). SHA-256 `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`.
- [NSIS 3.11](https://nsis.sourceforge.io/License), zlib/libpng installer with zlib compression. Licence incluse dans les distributions Windows : NSIS-COPYING.txt.
- yt-dlp public RSA verification key / clé publique RSA de vérification, format BCRYPT_RSAPUBLIC_BLOB, [yt-dlp public key](https://github.com/yt-dlp/yt-dlp/blob/master/public.key). This key authenticates checksum lists. Elle authentifie les listes de sommes de contrôle.

## Sources et statut des essais / Source availability and test status

Ces liens identifient les projets et versions. Ils ne constituent pas une offre de sources correspondantes complètes. Les sources de toutes les bibliothèques liées aux outils GPL et les attributions transitives de Deno restent à valider avant diffusion. Ne pas redistribuer ces paquets d'essai hors de l'équipe de validation.

These references identify upstream projects and versions. They are not a complete corresponding source offer. Full source coverage for the GPL tools and Deno attributions still require verification. Keep both test packages internal.

Respectez les conditions de YouTube et les droits des titulaires des contenus. Ce projet indépendant, sans affiliation avec YouTube ou Google, est réservé aux téléchargements autorisés. Use only material you are authorised to download. This independent project is unaffiliated with YouTube and Google.
