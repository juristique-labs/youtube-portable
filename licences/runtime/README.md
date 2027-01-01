# YouTube Portable 1.0.7 — Attribution / Notices

The original download glyph for this candidate is defined by packaging/icon.ps1.
The rounded tile, arrow and bar are constructed from coordinates using Windows
drawing primitives. No external picture, font, logo or previous icon is used as input.
The project distributes this script and its output under Apache-2.0. See NOTICE.
The icon is used for NSIS and the installed shortcuts. The application executable
is unchanged. For reproduction on Windows use pwsh -File packaging/icon.ps1.

L’icône des raccourcis et du programme d’installation est générée à partir de
primitives géométriques. Le dessin précédent est exclu des nouveaux paquets.
La marque et le nom du projet restent distincts des licences du code.

- Rust 1.100.1, x86_64-pc-windows-gnullvm. Rust-library.txt is the original
  COPYRIGHT-library.html document preserved as plain text from the installed
  toolchain. See also ../RUST-DEPENDENCIES.txt and ../fonts/.
- LLVM-MinGW 20261202 UCRT x86_64. LLVM.txt comes from the toolchain LICENSE.TXT.
  The compiler itself is excluded. Includes the LLVM exceptions.
- MinGW-w64 upstream notices retrieved from https://github.com/mingw-w64/mingw-w64
  (44440eafbd82db5accf0d0adb7ae07caf405a816). MinGW.txt = COPYING. The two COPYING.* directories supply the
  respective text files. DISCLAIMER and DISCLAIMER.PD are retained with .txt suffix.
  Inclusion is conservative and does not imply use of every listed object.
- NSIS: ../NSIS-COPYING.txt. External components: ../COMPOSANTS.md.

The notices cover the Windows build. Recheck the linker inputs, fonts and
upstream revisions when changing toolchains. SHA-256 values for the reference
files are recorded in SHA256.txt.
- Rust compiler-builtins and libm: https://github.com/rust-lang/rust/tree/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/compiler-builtins (LICENSE.txt and libm/LICENSE.txt).
