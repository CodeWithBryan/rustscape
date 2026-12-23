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

- **Password accounts.** A first install runs `setup-accounts.sh`, which
  installs MariaDB in the container, creates the original's `global`
  account database from its schema (`fixtures/sql/schema.sql`, shipped as
  `accounts-schema.sql`) and sets `use_auth = true` and
  `persist_accounts = true` with a local database user and a random
  password in `default.conf` (now readable by root and `rs09` only).
  Players then press **Create Account** on the client's title screen (date
  of birth, name, password: 5 to 20 characters, not the name), and log in
  with that password; it is stored as a BCrypt hash. A name that already
  has an account is refused. An existing host that still runs
  `use_auth = false` (any name logs in with any password; `install.sh`
  warns) is switched by running `/opt/rs09/deploy/setup-accounts.sh` once
  as root and restarting `rs09-world`. Character saves stay in
  `/opt/rs09/saves/players`, keyed by name, so the first account created
  with a name takes that name's existing save. On a host switched from
  `use_auth = false`, keep the port closed to everyone else until each
  friend has created the account for their old name. The schema has no unique
  index on names; `setup-accounts.sh` adds one so two creates of one name
  at once cannot both succeed. There is no e-mail, password reset or
  account removal: change a password or remove an account with `mariadb
  global` as root (`DELETE FROM members WHERE username = 'name';`).
- **No admin commands for friends.** With `dev = true` (the original's
  development setting, also in the world template) every player passes the
  command rights check and can run `::item`, `::tele`, `::setlevel` or
  `::shutdown`. A first install sets `dev = false` as well. An existing
  configuration is kept as it is: `install.sh` prints a warning when it
  still has `dev = true` or `noauth_default_admin = true`; edit
  `/opt/rs09/world/worldprops/default.conf` and restart `rs09-world`.
  Development mode also shortens some delays and adds debug messages, so
  those follow the original's non-development branches.
- **New characters start on Tutorial Island.** The tutorial's start, the
  character design and Skippy's skip are ported
  ([docs/tutorial-island.md](../docs/tutorial-island.md)); the rest of the
  tutorial is not, so a new player talks to Skippy and skips to the
  mainland. `/opt/rs09/deploy/add-player.py NAME` still gives a name a save
  that starts in Lumbridge with `tutorial:complete`, if a host prefers.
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
cargo build --release --locked -p rs09-server -p rs09-ge-dashboard
mkdir -p bundle && cp target/release/rs09-server target/release/rs09-ge-dashboard bundle/
cp -r assets/cache bundle/cache
cp -r runs/startup-loaders-oracle/template bundle/world
cp -r deploy bundle/deploy
cp fixtures/sql/schema.sql bundle/deploy/accounts-schema.sql
tar -C bundle -czf rs09-bundle.tar.gz .
```

Copy `rs09-bundle.tar.gz` and `create-container.sh` to the Proxmox host and
run, as root:

```bash
./create-container.sh ADDRESS/PREFIX GATEWAY rs09-bundle.tar.gz
```

It creates an unprivileged Ubuntu 24.04 container (2 cores, 4 GB, 8 GB disk
unless overridden), unpacks the bundle and runs `install.sh`, which installs
to `/opt/rs09` and enables `rs09-world.service` (and
`rs09-ge-dashboard.service` when the bundle has the dashboard; an older
bundle without it installs as before). The game listens on TCP
43594 and binary WebSocket 43595.

Clients connect with:

```powershell
rs09-client --connect ADDRESS:43594 --cache cache --world-cache cache
```

An empty cache directory is filled from the server on the first run.

## Grand Exchange dashboard

`rs09-ge-dashboard` ([docs/ge-dashboard.md](../docs/ge-dashboard.md)) is a
web page with the Grand Exchange's stock, offers, prices and trade volume
over time. `rs09-ge-dashboard.service` runs it as `rs09`: it reads
`/opt/rs09/world/data/eco/grandexchange.db` (the world's `paths.eco_data`)
read-only, keeps its own history in `/opt/rs09/ge-dashboard/history.db`
(90 days), takes item names from `/opt/rs09/cache` and listens on
`127.0.0.1:8090` only.

The world writes that database (`grand_exchange_data_path`): `install.sh`
and `rs09-update` create `/opt/rs09/world/data/eco` owned by `rs09`, so a
host installed before the exchange ran gets it at its next update. Until
the world has started once with the exchange, the page says the GE
database was not found and `journalctl -u rs09-ge-dashboard` logs the same
each minute; nothing else is wrong.

To let friends on the LAN see it, create `/etc/default/rs09-ge-dashboard`:

```bash
RS09_GE_DASHBOARD_AUTH=friends:choose-a-password
RS09_GE_DASHBOARD_ARGS=--listen 0.0.0.0:8090
```

then `systemctl restart rs09-ge-dashboard` and open
`http://ADDRESS:8090/` (basic auth, no TLS: keep it on the LAN or put a
reverse proxy with TLS in front). Without the file it stays on loopback;
`ssh -L 8090:127.0.0.1:8090 HOST` reaches it from another machine.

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
`journalctl -u rs09-update`. A release changes only the binaries and these
files; a release that needs new cache or world data needs a new bundle.
Releases also carry `rs09-ge-dashboard`: when its unit is installed (it is
copied with the other units), `rs09-update` replaces the dashboard binary
after the world has started and restarts the dashboard.
