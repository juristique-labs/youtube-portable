# YouTube Portable 1.0.7

[English](README.md) · [Français](README.fr.md) · [简体中文](README.zh-CN.md)

Aplicación independiente sin afiliación ni respaldo de YouTube o Google. Descarga únicamente vídeos individuales cuando lo permitan las [condiciones de YouTube](https://www.youtube.com/static?template=terms), la legislación y los titulares de derechos.

**Paquetes Windows · revisión de empaquetado r1.** [Fuentes y compilación](licences/SOURCES.md) · [Licencias](licences/COMPOSANTS.md).

1. En Windows 10 u 11 x64, ejecuta el instalador Setup o extrae todo el ZIP portátil y abre YouTube-Portable.exe. Elige Español arriba a la derecha.
2. Ambos paquetes incluyen yt-dlp, FFmpeg, FFprobe y Deno. Pega el enlace al abrir la aplicación. La verificación local no requiere conexión. Conserva la carpeta `outils` junto al programa. En caso de fallo, elige una copia válida de `outils` o autoriza la descarga para reparar los componentes. Si falla la verificación, se restauran los archivos gestionados. Conserva .ytp-transaction si se interrumpe la restauración.
3. Pega el enlace, pulsa **Analizar**, selecciona la resolución y el destino (Escritorio por defecto) y pulsa **Descargar MP4**. También puedes elegir WebM, MP3 o MP4 para DaVinci Resolve.
4. Para actualizar yt-dlp, importa yt-dlp.exe, SHA2-256SUMS y SHA2-256SUMS.sig de una misma versión oficial mediante la opción de actualización firmada.

Copyright (c) 2026 Pascal FROMAGER. Publicado bajo la marca Juristique® y desarrollado en Juristique Labs. Código original bajo [Apache 2.0](LICENSE). [Componentes de terceros](licences/COMPOSANTS.md).
