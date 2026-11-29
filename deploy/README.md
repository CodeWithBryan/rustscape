# Hosting the live world on Linux

Files for running `rs09-server --world` (see [docs/live-world.md](../docs/live-world.md)
for what that world does and does not do) as a service in a Proxmox LXC
container, and for updating it from GitHub releases.

Checked by hand on 2026-11-28 with commit d8cf49b under Ubuntu 24.04 (WSL):
the server builds, boots in under two seconds, listens on a non-loopback
address, two headless clients logged in at once and their characters were
saved, and Ctrl+C (SIGINT) stops it after a final save. It held about 2.3 GB
of memory with nobody playing. `install.sh`, `create-container.sh` and
`rs09-update` have not been run against a real container or release yet.

## What a host should know

- **No passwords.** The world directory's `default.conf` selects the
  original's development login (`use_auth = false`): any name is accepted
  with any password. Password login needs the SQL account storage, and the
  server has no account creation. Limit who can reach the port if that
  matters. `install.sh` sets `noauth_default_admin = false`.
- **No admin commands for friends.** With `dev = true` (the original's
  development setting, also in the world template) every player passes the
  command rights check and can run `::item`, `::tele`, `::setlevel` or
  `::shutdown`. A first install sets `dev = false` as well. An existing
  configuration is kept as it is: `install.sh` prints a warning when it
  still has `dev = true` or `noauth_default_admin = true`; edit
  `/opt/rs09/world/worldprops/default.conf` and restart `rs09-world`.
  Development mode also shortens some delays and adds debug messages, so
  those follow the original's non-development branches.
- **New characters need a starter save.** A new character starts on Tutorial
  Island and the tutorial is not ported: its hits miss and its experience is
  capped. Before a friend's first login run
  `/opt/rs09/deploy/add-player.py NAME` in the container, which starts them
  in Lumbridge with `tutorial:complete`. `starter.json` is a save the server
  wrote for a new character; replace it with a fresh one if the save format
  changes.
- **Capacity is not measured.** The service log (`journalctl -u rs09-world`)
  prints tick work times and the player count every minute.
- The cache and the world directory are not in this repository or in a
  release. They are copied once, in the bundle. Saves live in
  `/opt/rs09/saves` and are never replaced by an update.

## First install

Build a bundle on any Linux with glibc 2.39 or older than the container's
(Ubuntu 24.04 works), from a checkout that has `assets/cache` and the world
directory (`cargo xtask startup-loaders-oracle` extracts
`runs/startup-loaders-oracle/template`):

```bash
cargo build --release --locked -p rs09-server
mkdir -p bundle && cp target/release/rs09-server bundle/
cp -r assets/cache bundle/cache
cp -r runs/startup-loaders-oracle/template bundle/world
cp -r deploy bundle/deploy
tar -C bundle -czf rs09-bundle.tar.gz .
```

Copy `rs09-bundle.tar.gz` and `create-container.sh` to the Proxmox host and
run, as root:

```bash
./create-container.sh ADDRESS/PREFIX GATEWAY rs09-bundle.tar.gz
```

It creates an unprivileged Ubuntu 24.04 container (2 cores, 4 GB, 8 GB disk
unless overridden), unpacks the bundle and runs `install.sh`, which installs
to `/opt/rs09` and enables `rs09-world.service`. The game listens on TCP
43594 and binary WebSocket 43595.

Clients connect with:

```powershell
rs09-client --connect ADDRESS:43594 --cache cache --world-cache cache
```

An empty cache directory is filled from the server on the first run.

## Updates from releases

`.github/workflows/release.yml` publishes server releases
(`server-YYYY.MM.DD-SHA`, with `rs09-server-linux-x86_64.tar.gz` and its
checksum) and, separately, Windows client releases (`client-...`); see
[docs/releases.md](../docs/releases.md). Publishing a release by hand still
builds the server from its tag and attaches it. In the container,
`rs09-update.timer` runs `rs09-update` every five minutes. It considers only
server releases (`server-*`, and the hand-made `vX.Y.Z` ones), never a
client release: when the newest of them with the server asset has a tag
different from `/opt/rs09/RELEASE` and the asset's checksum matches, it stops the world (which saves every character), swaps the binary
(the old one is kept as `rs09-server.previous`), refreshes the files of this
directory and starts the world again. The server pulls; no credential for
the server exists anywhere else. Players online are disconnected for the
restart.

Check or force an update with `systemctl start rs09-update.service` and
`journalctl -u rs09-update`. A release changes only the binary and these
files; a release that needs new cache or world data needs a new bundle.
