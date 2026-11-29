# StreamNest

Clean, CleanMyMac-inspired interface: one decision per screen, every page fits without scrolling, real service logos, details behind ⓘ buttons and "Advanced" toggles. The Inter font and all logos are embedded, so the app stays a single portable file.

A colorful, friendly wizard that builds a **fully automated home streaming service**. It runs on macOS, Windows and Linux, ships as one portable executable with nothing to install, and is written in Rust.

Pick your options screen by screen. StreamNest then installs and **wires everything together**, on this computer or on a remote machine over SSH (on your home network or an online server).

## What it sets up

| Step | What you choose | What StreamNest automates |
|---|---|---|
| Destination | This computer, or a remote one (LAN / VPS) over SSH | SSH test, encrypted tunnel to reach services on online servers |
| Docker | Detects Docker & Compose | One-click OrbStack / Docker Desktop install (Homebrew, winget), Linux command, optional Portainer & Dozzle |
| Library | Movies, TV, Music | Every later screen adapts; skipped media types disappear |
| Account | One admin login, media folder | Same login on every app; TRaSH folder layout |
| Downloads | qBittorrent, Deluge or Transmission | Pre-seeded admin login, save paths, categories, seeding limits |
| VPN | 10 providers via Gluetun + custom WireGuard | Guided steps per provider, paste-a-`.conf` autofill, port forwarding (auto-updates qBittorrent), built-in kill switch, public IP check |
| Sources | All 560+ torrent indexers Prowlarr supports (public, free-account, private), searchable | Installed in Prowlarr via its API and tested; FlareSolverr on every source so Cloudflare checks pass automatically; synced to Sonarr/Radarr/Lidarr |
| Movies & TV | Sonarr, Radarr, Recyclarr | Root folders, download client, Prowlarr link, login |
| Languages | Preferred audio (original, any, or a language; prefer or only), subtitle languages, "only when needed" | Language custom format in Sonarr/Radarr, Bazarr subtitle profile + free providers, media-server metadata language |
| Quality | Save space (720p) · Full HD (1080p) · Best (4K), upgrades on/off | A "StreamNest" quality profile in Sonarr and Radarr |
| Music | Lidarr, audio quality (lossless / high / any), EPs & singles | Root folder with the matching quality + metadata profile |
| Streaming | Jellyfin, Plex, Emby or none | Jellyfin/Emby first-run wizard, libraries, API key · Plex claim + libraries |
| Cleanup | Maintainerr presets (days after watched, never watched, leaving soon, protect favourites) | Container + step-by-step rule guide |
| Extras | Bazarr, Jellyseerr/Overseerr/Ombi, Tautulli, Unpackerr, Jackett, Homepage | Only options that make sense with your choices are shown |
| Remote access | Cloudflare Tunnel or Tailscale | Connector container, list of hostnames to add, Homepage dashboard with live widgets |

When it finishes, **Mission control** shows every app's live status, VPN IP, links, logs, restart/update buttons, next steps and your API keys. Relaunching the app takes you straight there.

Folder layout follows the TRaSH-Guides convention (`data/torrents` + `data/media` on one mount), so imports are instant hardlinks.

## Download

Grab the latest build from the **Releases** page:

- **macOS** (Apple Silicon & Intel): `StreamNest-x.y.z-macOS.dmg` — open it and drag StreamNest to Applications. The app isn't notarized yet, so the first time, right-click it › Open (or run `xattr -dr com.apple.quarantine /Applications/StreamNest.app`).
- **Windows** (10/11, x64): `StreamNest-x.y.z-Windows-x64.exe` — a single portable file, nothing to install. SmartScreen may warn because it isn't code-signed: More info › Run anyway.

## Build

```bash
cargo build --release
```

To produce the release files (universal macOS `.dmg` + Windows `.exe`, cross-compiled locally with MinGW):

```bash
./scripts/build-release.sh
```

Output lands in `dist/`. The GitHub Actions workflow is kept as a manual fallback only.

### Linux build dependencies

```bash
sudo apt install libxkbcommon-dev libgl1-mesa-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev
```

## Command line

- `streamnest --install config.json` — headless install from a saved config (same pipeline as the UI)
- `streamnest --print-compose` — print the docker-compose generated from your saved choices

Your choices are saved in the OS config folder (`~/Library/Application Support/app.StreamNest.StreamNest` on macOS). It includes your admin password and API keys, the same as the stack's own `.env`.

## Remote machines

StreamNest uses your system `ssh` with key login (the Destination screen explains the two commands to set it up). On an **online server**, every port is bound to `127.0.0.1` and StreamNest reaches the apps through an SSH tunnel, so nothing is exposed to the internet.

## Credits

- Service logos: [homarr-labs/dashboard-icons](https://github.com/homarr-labs/dashboard-icons). Each logo is a trademark of its owner and is shown only to identify the service.
- Font: [Inter](https://rsms.me/inter/) by Rasmus Andersson (SIL Open Font License).
