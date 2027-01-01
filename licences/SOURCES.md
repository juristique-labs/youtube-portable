# YouTube Portable 1.0.6 · Sources / Source code · Windows x64 r1

**FR** — Cet index accompagne l’installateur et le ZIP. Pour consulter les sources, ouvrez les liens HTTPS ci-dessous ou copiez les adresses depuis ce fichier texte. Aucun compte de notre projet ni paiement supplémentaire n’est requis. Les liens externes renvoient à des tiers. Les révisions candidates sont identifiées comme telles.

**EN** — Both Windows packages use this index. Open or copy the HTTPS links below to obtain upstream sources at no extra charge. Candidate build recipes are explicitly marked. See the [binary versions, hashes and notices](COMPOSANTS.md).

**ES** — Enlaces a los códigos fuente y a las instrucciones de compilación. Las recetas candidatas de Gyan no están confirmadas.
**简体中文** — 以下列出源代码和构建说明。标注为候选的配方尚未确认为 Gyan 实际使用的配方。

## YouTube Portable

[Code original 1.0.6 / Original application](https://github.com/juristique-labs/youtube-portable/tree/v1.0.6) · [Apache 2.0](../LICENSE) · [NOTICE](../NOTICE). © 2026 Pascal FROMAGER. Juristique® · Juristique Labs. The r1 packaging patch and source archive accompany the Windows packages. Only the packaging and documents differ from the original tag. The four tools are separate executables with their own terms.

## yt-dlp.exe · 2026.11.23 · Windows x64

- [Archive de l’éditeur / Publisher archive](https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp.tar.gz) · [Dépôt complet au tag / Full tag archive](https://codeload.github.com/yt-dlp/yt-dlp/tar.gz/refs/tags/2026.11.23).
- [Construction Windows](https://github.com/yt-dlp/yt-dlp/blob/2026.11.23/.github/workflows/build.yml) · [PyInstaller entry point](https://github.com/yt-dlp/yt-dlp/blob/2026.11.23/bundle/pyinstaller.py) · [Dépendances et empreintes / Locked inputs](https://github.com/yt-dlp/yt-dlp/tree/2026.11.23/bundle/requirements) · [Scripts](https://github.com/yt-dlp/yt-dlp/tree/2026.11.23/devscripts).
- [PyInstaller utilisé / Actual PyInstaller source](https://github.com/yt-dlp/Pyinstaller-Builds/releases/download/2026.11.16.221544/pyinstaller-6.22.3.tar.gz) · [commit](https://github.com/pyinstaller/pyinstaller/tree/7e66014fea8c7412071f0eec1e82fd3fc3fe5d37) · [archive](https://codeload.github.com/pyinstaller/pyinstaller/tar.gz/7e66014fea8c7412071f0eec1e82fd3fc3fe5d37).
- [CPython 3.14.10](https://www.python.org/ftp/python/3.14.10/Python-3.14.10.tar.xz) · [scripts Windows / Windows build](https://github.com/python/cpython/tree/v3.14.10/PCbuild) · [SQLite 3.50.4](https://www.sqlite.org/2025/sqlite-src-3500400.zip) · [OpenSSL 3.5.9](https://github.com/openssl/openssl/tree/openssl-3.5.9).
- [curl-impersonate 2.3.1](https://codeload.github.com/lexiforest/curl-impersonate/tar.gz/refs/tags/v2.3.1) · [scripts et correctifs / Build and patches](https://github.com/lexiforest/curl-impersonate/tree/v2.3.1) · [bibliothèque Windows de référence / Reference Windows library](https://github.com/lexiforest/curl-impersonate/releases/download/v2.3.1/libcurl-impersonate-v2.3.1.x86_64-win32.tar.gz).
- [Scripts du moteur JavaScript / JS sources](https://github.com/yt-dlp/ejs/tree/v0.8.0) · [certificats / CA bundle](https://github.com/certifi/python-certifi) · [licences de l’exécutable / Bundled software](tiers/yt-dlp-THIRD_PARTY_LICENSES.txt) · [GPLv3](tiers/GPL-3.0.txt).

### Sources Python / Python source distributions

Versions épinglées pour Windows. Les pages PyPI proposent les archives sources sous « Source Distribution ». La liste des outils de compilation n’est pas une liste des seuls modules inclus. The build profile also includes build-only inputs. Use the source distributions, not the binary wheels.
- [altgraph 0.17.5](https://pypi.org/project/altgraph/0.17.5/#files)
- [brotli 1.2.1](https://pypi.org/project/brotli/1.2.1/#files)
- [certifi 2026.10.23](https://pypi.org/project/certifi/2026.10.23/#files)
- [cffi 2.1.1](https://pypi.org/project/cffi/2.1.1/#files)
- [charset-normalizer 3.5.2](https://pypi.org/project/charset-normalizer/3.5.2/#files)
- [curl-cffi 0.17.0](https://pypi.org/project/curl-cffi/0.17.0/#files)
- [idna 3.20](https://pypi.org/project/idna/3.20/#files)
- [macholib 1.16.4](https://pypi.org/project/macholib/1.16.4/#files)
- [mutagen 1.48.1](https://pypi.org/project/mutagen/1.48.1/#files)
- [packaging 26.3](https://pypi.org/project/packaging/26.3/#files)
- [pefile 2024.8.26](https://pypi.org/project/pefile/2024.8.26/#files)
- [pycparser 3.12](https://pypi.org/project/pycparser/3.12/#files)
- [pycryptodomex 3.24.2](https://pypi.org/project/pycryptodomex/3.24.2/#files)
- [pyinstaller-hooks-contrib 2026.9](https://pypi.org/project/pyinstaller-hooks-contrib/2026.9/#files)
- [pywin32-ctypes 0.2.3](https://pypi.org/project/pywin32-ctypes/0.2.3/#files)
- [requests 2.34.2](https://pypi.org/project/requests/2.34.2/#files)
- [setuptools 84.2.1](https://pypi.org/project/setuptools/84.2.1/#files)
- [urllib3 2.8.0](https://pypi.org/project/urllib3/2.8.0/#files)
- [websockets 17.4](https://pypi.org/project/websockets/17.4/#files)
- [yt-dlp-ejs 0.8.0](https://pypi.org/project/yt-dlp-ejs/0.8.0/#files)

## ffmpeg.exe + ffprobe.exe · Gyan Essentials 9.1

[Distribution Gyan](https://github.com/GyanD/codexffmpeg/releases/tag/9.1) · [notice et configuration / configuration](tiers/ffmpeg-Gyan-README.txt) · [GPLv3, articles 1 et 6 d](tiers/GPL-3.0.txt) · [licences](tiers/ffmpeg-LICENSE.md).

La première ligne désigne la révision FFmpeg indiquée par Gyan pour les deux programmes. Les 38 autres références reprennent son inventaire. Une ligne ne prouve pas que le composant est lié à chacun des deux programmes. Les recettes MSYS2 renvoient aux fichiers PKGBUILD et aux correctifs identifiés. La révision x264 est une correspondance candidate. Les archives amont ne démontrent ni les modifications locales éventuelles ni les scripts effectivement employés par Gyan. Cet inventaire ne garantit donc pas la disponibilité de la totalité des sources correspondantes.

The first row identifies the FFmpeg revision for both tools. The other 38 references follow the supplier’s inventory. The x264 revision and MSYS2 recipes are candidates. The exact downstream build scripts and any distributor patches remain unconfirmed. This index does not establish full corresponding-source coverage.

| Composant / Component | Version | Source | Portée / Scope |
|---|---|---|---|
| FFmpeg + FFprobe | 9.1 | [74e4393595cf2b5857f0da925c4e0dd74ea306e5](https://codeload.github.com/FFmpeg/FFmpeg/tar.gz/74e4393595cf2b5857f0da925c4e0dd74ea306e5) | FFmpeg / FFprobe |
| amf-headers | 1.5.3-1 | [57ee0cfb0e1a08d9041f77435653794c1b012be0](https://codeload.github.com/GPUOpen-LibrariesAndSDKs/AMF/tar.gz/57ee0cfb0e1a08d9041f77435653794c1b012be0) | Amont / upstream |
| aom | v3.15.3-196-ge0425ecc02 | [e0425ecc02018ed18a942d46aa08be4972726d2d](https://codeload.github.com/libsdl-org/aom/tar.gz/e0425ecc02018ed18a942d46aa08be4972726d2d) | Amont / upstream |
| avisynth+ | v3.7.6-82-gb5ec8855 | [b5ec8855269abc00cb67aa38f73b9f070453bc77](https://codeload.github.com/AviSynth/AviSynthPlus/tar.gz/b5ec8855269abc00cb67aa38f73b9f070453bc77) | Amont / upstream |
| cairo | 1.18.6-9-g07adef44b | [07adef44b00a9765e9bdb92c4e6f3772debc83c2](https://codeload.github.com/sailfishos-mirror/cairo/tar.gz/07adef44b00a9765e9bdb92c4e6f3772debc83c2) | Amont / upstream |
| curl | curl-8_23_0-379-g9637d6b844 | [9637d6b8444ce4fdd8d58eb2cf7ec9a5770a82ac](https://codeload.github.com/curl/curl/tar.gz/9637d6b8444ce4fdd8d58eb2cf7ec9a5770a82ac) | Amont / upstream |
| ffnvcodec | n13.1.15.0-4-gf205307 | [f2053071ea93137255b6dcf42e9b4c9e0965a44e](https://codeload.github.com/FFmpeg/nv-codec-headers/tar.gz/f2053071ea93137255b6dcf42e9b4c9e0965a44e) | Amont / upstream |
| freetype | VER-2-15-0-30-gdbb00e52 | [dbb00e529e69a2be629a9ef98498e4f9b188aab1](https://codeload.github.com/freetype/freetype/tar.gz/dbb00e529e69a2be629a9ef98498e4f9b188aab1) | Amont / upstream |
| fribidi | v1.0.18 | [15393e4937aa95bcf865d92143735746aeb654fa](https://codeload.github.com/fribidi/fribidi/tar.gz/15393e4937aa95bcf865d92143735746aeb654fa) | Amont / upstream |
| game-music-emu | 0.6.3-250-g8238afd | [8238afd9503a59ffcec0e2685584d5ce819ad7c6](https://codeload.github.com/libgme/game-music-emu/tar.gz/8238afd9503a59ffcec0e2685584d5ce819ad7c6) | Amont / upstream |
| gsm | 1.0.24-1 | [f6ae36581d8dd1f6878442575cc8471830b863ed](https://github.com/msys2/MINGW-packages/tree/f6ae36581d8dd1f6878442575cc8471830b863ed/mingw-w64-gsm) | Version et révision de paquet concordantes ; provenance Gyan non prouvée. Dossier : 0001-adapt-makefile-to.mingw.patch, 0002-adapt-config-h-to.mingw.patch, 0003-fix-ln.mingw.patch, 0004-use-cc-instead-of-gcc.patch, PKGBUILD |
| harfbuzz | 15.1.0-143-g7621b1cf | [7621b1cf8e127ad8fde0c0014d92e55687506f2f](https://codeload.github.com/harfbuzz/harfbuzz/tar.gz/7621b1cf8e127ad8fde0c0014d92e55687506f2f) | Amont / upstream |
| lame | 4.0-1 | [d720ba08636ba43d84429b30fd7daeaa2474b346](https://github.com/msys2/MINGW-packages/tree/d720ba08636ba43d84429b30fd7daeaa2474b346/mingw-w64-lame) | Version et révision de paquet concordantes ; provenance Gyan non prouvée. Dossier : 0002-07-field-width-fix.all.patch, 0005-no-gtk.all.patch, 0006-dont-use-outdated-symbol-list.patch, 0008-skip-termcap.patch, 0010-frontend-utf8-id3v2-setters.patch, PKGBUILD |
| libass | 0.17.5-25-g21b5a54 | [21b5a54fceff49c126c201d4b51c6445287a5072](https://codeload.github.com/libass/libass/tar.gz/21b5a54fceff49c126c201d4b51c6445287a5072) | Amont / upstream |
| libssh | 0.12.2-1 | [819d47a3e1a3e0e08055291a064a67052b75246a](https://github.com/msys2/MINGW-packages/tree/819d47a3e1a3e0e08055291a064a67052b75246a/mingw-w64-libssh) | Candidat MSYS2, non attribué avec certitude à Gyan : PKGBUILD, 002-libssh-fix-pkgconfig.patch |
| libvo-amrwbenc | v0.1.3-7-g884dd24 | [884dd247dbeb6b2bd2cd3291c4872de95700291f](https://codeload.github.com/mstorsjo/vo-amrwbenc/tar.gz/884dd247dbeb6b2bd2cd3291c4872de95700291f) | Amont / upstream |
| libvpl | v2.17.0-2-g412c5cf | [412c5cffe3022d5ebb8a955c3b30afe7bd2e3929](https://codeload.github.com/intel/libvpl/tar.gz/412c5cffe3022d5ebb8a955c3b30afe7bd2e3929) | Amont / upstream |
| libwebp | v1.6.0-398-g7c382bd | [7c382bd1c50c292af29409c9300835ba2084bc3a](https://codeload.github.com/webmproject/libwebp/tar.gz/7c382bd1c50c292af29409c9300835ba2084bc3a) | Amont / upstream |
| openal-soft | 255a0e2785 | [255a0e278578bb369cf1a095c7c9657bf449a80e](https://codeload.github.com/kcat/openal-soft/tar.gz/255a0e278578bb369cf1a095c7c9657bf449a80e) | Amont / upstream |
| opencore-amr | 0.1.6-1 | [f6ae36581d8dd1f6878442575cc8471830b863ed](https://github.com/msys2/MINGW-packages/tree/f6ae36581d8dd1f6878442575cc8471830b863ed/mingw-w64-opencore-amr) | Candidat MSYS2, non attribué avec certitude à Gyan : PKGBUILD,  |
| openjpeg2 | 2.5.4-2 | [0780fb5bde9b70b3a2b39af309f31b01d893a80e](https://github.com/msys2/MINGW-packages/tree/0780fb5bde9b70b3a2b39af309f31b01d893a80e/mingw-w64-openjpeg2) | Candidat MSYS2, non attribué avec certitude à Gyan : PKGBUILD, 0004-mingw-disable-java.patch, 0006-openjpeg-2.1.0-stdcall-for-all-win.patch, 1ad9bec2c12ee445ce23e660f5e4fe870b9d5e09.patch |
| openmpt | libopenmpt-0.2.6774-beta20-11233-g8ec17a9c | [8ec17a9c2084ac43720fec0f5c973cb7a9ab3b53](https://codeload.github.com/OpenMPT/openmpt/tar.gz/8ec17a9c2084ac43720fec0f5c973cb7a9ab3b53) | Amont / upstream |
| opus | v1.6.1-101-g0145a624 | [0145a6248c2171bb6c4e03fb54fe016b5123e37e](https://codeload.github.com/xiph/opus/tar.gz/0145a6248c2171bb6c4e03fb54fe016b5123e37e) | Amont / upstream |
| rubberband | v4.0.0-2-ge4296ac | [e4296ac80b1170018a110bc326fd0d45a0eb27d6](https://codeload.github.com/breakfastquay/rubberband/tar.gz/e4296ac80b1170018a110bc326fd0d45a0eb27d6) | Amont / upstream |
| SDL | release-3.4.0-1837-gfda4ece27 | [fda4ece2775c80faf42e548c1631b4dd91b74469](https://codeload.github.com/libsdl-org/SDL/tar.gz/fda4ece2775c80faf42e548c1631b4dd91b74469) | Amont / upstream |
| speex | Speex-1.2.1-58-g09b569d | [09b569d1b437e5edccf3406a38714ad795e46d38](https://codeload.github.com/xiph/speex/tar.gz/09b569d1b437e5edccf3406a38714ad795e46d38) | Amont / upstream |
| srt | v1.5.7-25-g80e0bc4 | [80e0bc48adb8dbc0d4d4635a65a08f31ebd20022](https://codeload.github.com/Haivision/srt/tar.gz/80e0bc48adb8dbc0d4d4635a65a08f31ebd20022) | Amont / upstream |
| theora | v1.2.0alpha1-224-g28fd5ec | [28fd5ec77f0ad0e07a371cef1047828116f6bd8a](https://codeload.github.com/xiph/theora/tar.gz/28fd5ec77f0ad0e07a371cef1047828116f6bd8a) | Amont / upstream |
| vaapi | 2.11.0.pre1-281-gf052e984 | [f052e984e0c8bf10784198cc311b23c567b1367f](https://codeload.github.com/intel/libva/tar.gz/f052e984e0c8bf10784198cc311b23c567b1367f) | Amont / upstream |
| vapoursynth | R82-2-gdfe97e09 | [dfe97e09ee0dd76ba495635dbd776361ed66c273](https://codeload.github.com/vapoursynth/vapoursynth/tar.gz/dfe97e09ee0dd76ba495635dbd776361ed66c273) | Amont / upstream |
| vidstab | v1.1.0-291-ge2445c4 | [e2445c4081658318223762a696eb1c645c2d7168](https://codeload.github.com/georgmartius/vid.stab/tar.gz/e2445c4081658318223762a696eb1c645c2d7168) | Amont / upstream |
| vmaf | v3.2.1-71-ga6ed0f1 | [a6ed0f18285cab504b779bbccb0bbaddc3bf44c2](https://codeload.github.com/Netflix/vmaf/tar.gz/a6ed0f18285cab504b779bbccb0bbaddc3bf44c2) | Amont / upstream |
| vorbis | v1.3.7-37-g1b75110b | [1b75110b5a2754ba1931d82dd83cb822b266a21d](https://codeload.github.com/xiph/vorbis/tar.gz/1b75110b5a2754ba1931d82dd83cb822b266a21d) | Amont / upstream |
| vpx | v1.17.0-100-ge019cffb8 | [e019cffb8afbe2a4bd4b8af31f8bb6f7985f0e93](https://codeload.github.com/webmproject/libvpx/tar.gz/e019cffb8afbe2a4bd4b8af31f8bb6f7985f0e93) | Amont / upstream |
| x264 | 0.165.3223 | [0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee](https://codeload.github.com/LizardByte-infrastructure/x264/tar.gz/0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee) | Candidat / candidate |
| x265 | 4.3-107-g0aa41217 | [0aa4121746654e88564d0dfa16143f60ad6eabff](https://codeload.github.com/Multicorewareinc/x265/tar.gz/0aa4121746654e88564d0dfa16143f60ad6eabff) | Amont / upstream |
| xvidcore | 1.3.7-5 | [f6ae36581d8dd1f6878442575cc8471830b863ed](https://github.com/msys2/MINGW-packages/tree/f6ae36581d8dd1f6878442575cc8471830b863ed/mingw-w64-xvidcore) | Candidat MSYS2, non attribué avec certitude à Gyan : PKGBUILD, 0001-remove-dll-option-clang.patch |
| zeromq | 4.3.5-5 | [72f950d88ac5e5d29e23ded555db81e4b3077ccf](https://github.com/msys2/MINGW-packages/tree/72f950d88ac5e5d29e23ded555db81e4b3077ccf/mingw-w64-zeromq) | Candidat MSYS2, non attribué avec certitude à Gyan : PKGBUILD, a02cbd0646175a44edb1d636911eb8dae12ec13f.patch |
| zimg | release-3.0.6-253-g67e0603 | [67e0603271c080e22c8429856dd4a8a56587e61e](https://codeload.github.com/sekrit-twc/zimg/tar.gz/67e0603271c080e22c8429856dd4a8a56587e61e) | Amont / upstream |

### Archives et correctifs associés / Additional upstream sources and patches

- [Xvid 1.3.7](https://downloads.xvid.com/downloads/xvidcore-1.3.7.tar.bz2) · [GSM 1.0.24](https://www.quut.com/gsm/gsm-1.0.24.tar.gz) · [libssh 0.12.2](https://www.libssh.org/files/0.12/libssh-0.12.2.tar.xz).
- [LAME 4.0](https://downloads.sourceforge.net/lame/lame-4.0.tar.gz) · [OpenCORE AMR 0.1.6](https://downloads.sourceforge.net/opencore-amr/opencore-amr-0.1.6.tar.gz).
- [OpenJPEG 2.5.4](https://codeload.github.com/uclouvain/openjpeg/tar.gz/refs/tags/v2.5.4) · [correctif candidat / candidate patch](https://github.com/uclouvain/openjpeg/commit/1ad9bec2c12ee445ce23e660f5e4fe870b9d5e09.patch).
- [ZeroMQ 4.3.5](https://github.com/zeromq/libzmq/releases/download/v4.3.5/zeromq-4.3.5.tar.gz) · [correctif inverse candidat / candidate reverse patch](https://github.com/zeromq/libzmq/commit/a02cbd0646175a44edb1d636911eb8dae12ec13f.patch).
- [GnuTLS 3.8.13](https://www.gnupg.org/ftp/gcrypt/gnutls/v3.8/gnutls-3.8.13.tar.xz) · [FFmpeg 9.1](https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz) · [x264 upstream](https://code.videolan.org/videolan/x264) · [autre miroir x264 / alternate mirror](https://codeload.github.com/ossia/x264/tar.gz/0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee).
- Les autres révisions et correctifs éventuellement employés pour les dépendances statiques ne peuvent pas être déduits des options de configuration seules. The build switches alone do not identify all statically linked sources or local changes.

## Deno 2.9.8

[Sources Windows et fichiers de construction / Sources and build files](https://github.com/denoland/deno/tree/v2.9.8) · [verrou / lockfile](https://github.com/denoland/deno/blob/v2.9.8/Cargo.lock) · [V8](https://github.com/v8/v8/tree/15.0.245.2) · [TypeScript](https://github.com/microsoft/TypeScript/tree/v6.0.3) · [notices](COMPOSANTS.md). Les mentions des dépendances natives identifiées sont jointes. Exhaustivité des attributions transitives non certifiée. No claim of exhaustive transitive attribution.

## Code et ressources / Code and assets

[Notices Rust](RUST-DEPENDENCIES.txt) · [Bibliothèques d’exécution / Runtime](runtime/README.md) · [Outil d’installation / NSIS](https://sourceforge.net/projects/nsis/files/NSIS%203/3.11/) · [Provenance, icône et polices / Provenance, icon and fonts](COMPOSANTS.md). Le catalogue des quatre binaires est fourni dans components.json. Les versions indiquées correspondent aux fichiers fournis avant toute mise à jour par l’utilisateur.
