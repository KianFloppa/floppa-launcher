# Floppa Launcher

The free launcher for **[Floppa Mining](https://floppamining.com/)** and KianFloppa's other game projects, for
**Windows and Linux**. It installs the games, keeps them up to date and shows the newest patch notes.

**Download:** https://floppamining.com/download/

This repository holds the launcher's full source code (Rust, in [`rust/`](rust/)), so anyone can read exactly what it
does before running it.

## What it does

- Installs a game, updates it when a new version is out, and starts it.
- Checks every download against its **SHA-256** checksum before using it. A file that doesn't match is thrown away.
- Downloads only the parts of a game that changed in an update, compressed, so updates are small.
- Stays in the tray while you play, so it can tell you about updates. Windows notifications are **off** by default.
- Optional: sign in with your Floppa account to see which friends are online.

## What it talks to

| Address | Why |
|---|---|
| `floppamining.com` | The list of games, their newest versions and checksums, and the patch notes |
| `github.com` (releases of this repository) | The game and launcher downloads themselves |
| `api.floppamining.com` | Only when you sign in: your Floppa account and friends list |
| The other games' sites (`*.pages.dev`, `felony.floppaland.com`) | Those games' newest versions and patch notes |
| `127.0.0.1:47732` (your own PC) | Makes sure only one launcher runs at a time, and lets a game ask it to update |

Nothing else. No ads, no trackers.

## Where it installs

- **Windows:** `%APPDATA%\FloppaMining\` (your user folder, no admin rights needed).
- **Linux:** a folder you choose before the first install.

Uninstalling is deleting that folder (and the shortcuts, if you made any).

## Builds

The Windows launcher is built by GitHub Actions from this source
([workflow](.github/workflows/launcher-windows.yml)); every build and game download is published on this repository's
[releases](https://github.com/KianFloppa/floppamining-launcher/releases). Building it yourself:

```
cd rust
cargo build --release
```

Build, release and history notes for maintainers: [docs/MAINTAINERS.md](docs/MAINTAINERS.md).

## Links

- Play in the browser (no download): https://floppamining.com/play/
- Android: https://floppamining.com/download/android/
- Patch notes: https://floppamining.com/updates/
- Security: https://floppaland.com/security/

## License

The launcher's source code is under the [MIT License](LICENSE). The games, their names, logos and artwork are not.
