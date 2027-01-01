# Journal des versions

## 1.0.7

- Mise à jour signée de yt-dlp : validation avant remplacement et restauration conjointe de la preuve et du programme en cas d’erreur.
- Installation Windows : contrôle local des composants, restauration automatique des fichiers gérés en cas d’échec et nettoyage des copies identiques reconnues.
- Compression renforcée pour les deux distributions Windows x64 complètes.

## 1.0.6

- Installation et ZIP Windows x64 complets. Les quatre outils sont fournis, vérifiés et exécutés séparément.
- Adresse accessible dès l’ouverture, MP4 par défaut. Maintenance réservée à la vérification, à la réparation et aux mises à jour.
- Installation avec sauvegarde des outils antérieurs et conservation des préférences.
- Notices des logiciels tiers intégrées. Révision d’emballage r1 : accès aux sources, guides et nom des deux paquets. Code de l’application inchangé par rapport au tag v1.0.6.

## 1.0.5

- Nouvelle icône reproductible pour le programme d’installation et les raccourcis Windows.
- Notices de la bibliothèque standard Rust, LLVM et MinGW-w64 dans les deux distributions.
- Tests complémentaires de transfert incomplet, restauration et nouvelle installation hors ligne.
- Conservation du catalogue qualifié de la 1.0.4 et de son tag local.

## 1.0.4

- Retrait de yt-dlp, FFmpeg, FFprobe et Deno des deux paquets Windows.
- Gestionnaire multilingue avec vérification locale, installation sur demande par HTTPS ou depuis un dossier et réparation ciblée.
- Import de mises à jour yt-dlp avec contrôle de la signature et de l’empreinte.

## 1.0.3

- Installateur par utilisateur et archive ZIP portable pour Windows x64, avec les quatre outils et leurs notices. Candidats locaux avant validation de la redistribution.
- Ajout de l’espagnol et du chinois simplifié à l’interface et aux messages. Police Noto Sans CJK SC embarquée sous OFL 1.1.

### English

- Per-user Windows x64 installer and portable ZIP with all four tools and notices. Packaging revision r1 updates documentation, source links and artifact names only.
- Spanish and Simplified Chinese UI and status messages. Embedded Noto Sans CJK SC under OFL 1.1.

## 1.0.2

- Interface claire avec aperçu, choix de résolution et dossier de destination regroupés dans la fenêtre principale.
- Sélection du français ou de l’anglais dans l’en-tête. La langue, le dossier et la résolution sont mémorisés.
- Démarrage en MP4 sans réencodage vidéo. Les autres formats restent accessibles dans le menu Format.

### English

- Light interface with a video preview, resolution controls and destination folder in the main window.
- Switch between French and English in the header. Language, folder and resolution persist across sessions.
- Each launch starts in MP4 without video re-encoding. Other formats remain available in the Format menu.

## 1.0.1 — 5 décembre 2026

- Analyse des vidéos longues à partir des seules métadonnées nécessaires au choix des formats.
- Collage d’une URL avec Ctrl+V, Maj+Inser et le menu du clic droit dans le champ d’adresse.

### Préparation de la publication / Pre-publication

- Mise à jour de Serde et serde_json dans Cargo.lock après audit de sécurité. Les tests réseau utilisent désormais des URL autorisées fournies pour la session.
- Updated Serde and serde_json in Cargo.lock after a security review. Network tests now use authorized URLs supplied for the session.

## 1.0.0 — 5 décembre 2026

- Première version portable pour Windows x64, avec interface en français.
- Analyse de vidéos YouTube individuelles et sélection des résolutions disponibles de 480p à 4K.
- Téléchargement MP4 et WebM, extraction MP3 et profil MP4 H.264/AAC pour DaVinci Resolve Studio.
- Suivi de la progression, annulation et enregistrement sur le Bureau par défaut.
- Préférences locales et mise à jour vérifiée de yt-dlp depuis la publication stable officielle.
