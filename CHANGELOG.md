# Journal des versions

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
