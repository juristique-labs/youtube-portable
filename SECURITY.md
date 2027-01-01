# Security · YouTube Portable 1.0.6

Report suspected vulnerabilities privately through GitHub’s **Report a vulnerability** option if available. Otherwise request a private channel from the maintainer without disclosing exploit details. Include the application version, Windows version, affected component and minimal reproduction. Remove personal URLs, cookies, paths, tokens and identifying screenshots.

Both internal Windows packages include four pinned tools in outils. No external program is required to fetch them on first launch. The application uses an embedded [manifest](components.json). Online installation requires user action and restricts HTTPS transfers to GitHub and its release asset host. The application checks SHA-256 for downloaded files and extracted tools, checks Deno through Windows trust services and verifies signed yt-dlp updates using the embedded public key. An external JSON edit cannot authorize a new executable.

Keep the application and outils in a private writable directory. If verification fails, close other instances and retry with official, matching files. Never disable Windows protections. Hashes establish a match with the selected reference. Obtain the application itself from a trusted source.
