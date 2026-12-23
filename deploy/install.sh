#!/bin/bash
# Run as root INSIDE the game container, next to an unpacked bundle:
#   ./install.sh [BUNDLE_DIR]
# BUNDLE_DIR (default: this script's directory's parent) holds
#   rs09-server            the Linux binary
#   cache/                 the revision 530 cache (assets/cache)
#   world/                 the world directory (worldprops/default.conf, data/configs)
#   deploy/                this directory
#   rs09-ge-dashboard      optional: the Grand Exchange dashboard binary
#                          (docs/ge-dashboard.md); older bundles lack it
# Safe to run again: saves are never touched, and an existing world
# configuration is kept.
set -euo pipefail

BUNDLE="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
ROOT=/opt/rs09

for needed in rs09-server cache world/worldprops/default.conf deploy/rs09-world.service deploy/setup-accounts.sh deploy/accounts-schema.sql; do
    [ -e "$BUNDLE/$needed" ] || { echo "bundle is missing $needed" >&2; exit 1; }
done

id rs09 >/dev/null 2>&1 || useradd --system --home-dir "$ROOT" --shell /usr/sbin/nologin rs09
mkdir -p "$ROOT/bin" "$ROOT/saves" "$ROOT/deploy"

systemctl stop rs09-world.service 2>/dev/null || true
install -m 755 "$BUNDLE/rs09-server" "$ROOT/bin/rs09-server"
rm -rf "$ROOT/cache.new" && cp -r "$BUNDLE/cache" "$ROOT/cache.new"
rm -rf "$ROOT/cache" && mv "$ROOT/cache.new" "$ROOT/cache"
if [ ! -e "$ROOT/world/worldprops/default.conf" ]; then
    # Prepared beside the live path and moved into place only once every
    # step passed, so a failed first install (MariaDB not installing, say)
    # runs all of it again rather than keeping a configuration that accepts
    # any password.
    rm -rf "$ROOT/world.new" && cp -r "$BUNDLE/world" "$ROOT/world.new"
    # Friends are regular players, not administrators. Development mode off
    # as well: with `dev = true` every player passes the command rights
    # check (CommandSystem's isDevMode branch) and can run ::item, ::tele,
    # ::setlevel or ::shutdown.
    sed -i -E 's/^noauth_default_admin[[:space:]]*=[[:space:]]*true/noauth_default_admin = false/' "$ROOT/world.new/worldprops/default.conf"
    sed -i -E 's/^dev[[:space:]]*=[[:space:]]*true/dev = false/' "$ROOT/world.new/worldprops/default.conf"
    # Password accounts: players create an account on the title screen and
    # log in with its password (MariaDB holds the accounts).
    "$BUNDLE/deploy/setup-accounts.sh" "$ROOT/world.new/worldprops/default.conf" "$BUNDLE/deploy/accounts-schema.sql"
    rm -rf "$ROOT/world" && mv "$ROOT/world.new" "$ROOT/world"
fi
# A kept configuration is not changed, but say so when it lets every player
# run administrator commands.
if grep -Eq '^(dev|noauth_default_admin)[[:space:]]*=[[:space:]]*true' "$ROOT/world/worldprops/default.conf"; then
    echo "WARNING: $ROOT/world/worldprops/default.conf has dev = true or noauth_default_admin = true:" >&2
    echo "         every player can run administrator commands. Set both to false and restart rs09-world." >&2
fi
if grep -Eq '^use_auth[[:space:]]*=[[:space:]]*false' "$ROOT/world/worldprops/default.conf"; then
    echo "WARNING: $ROOT/world/worldprops/default.conf has use_auth = false: any name logs in with any" >&2
    echo "         password. Run $ROOT/deploy/setup-accounts.sh and restart rs09-world." >&2
fi
install -m 755 "$BUNDLE/deploy/add-player.py" "$BUNDLE/deploy/rs09-update" "$BUNDLE/deploy/setup-accounts.sh" "$ROOT/deploy/"
install -m 644 "$BUNDLE/deploy/starter.json" "$BUNDLE/deploy/accounts-schema.sql" "$ROOT/deploy/"
install -m 644 "$BUNDLE/deploy/rs09-world.service" "$BUNDLE/deploy/rs09-update.service" "$BUNDLE/deploy/rs09-update.timer" /etc/systemd/system/
[ -e "$BUNDLE/RELEASE" ] && cp "$BUNDLE/RELEASE" "$ROOT/RELEASE"

# The Grand Exchange dashboard, when the bundle has it: read-only on the
# world's GE database, its own history under ge-dashboard/, loopback only
# unless /etc/default/rs09-ge-dashboard says otherwise (deploy/README.md).
DASHBOARD=false
if [ -e "$BUNDLE/rs09-ge-dashboard" ] && [ -e "$BUNDLE/deploy/rs09-ge-dashboard.service" ]; then
    DASHBOARD=true
    systemctl stop rs09-ge-dashboard.service 2>/dev/null || true
    install -m 755 "$BUNDLE/rs09-ge-dashboard" "$ROOT/bin/rs09-ge-dashboard"
    install -m 644 "$BUNDLE/deploy/rs09-ge-dashboard.service" /etc/systemd/system/
    mkdir -p "$ROOT/ge-dashboard"
    chown rs09:rs09 "$ROOT/ge-dashboard"
fi

# The server writes only under saves/ and the Grand Exchange database
# directory (grand_exchange_data_path "@data/eco", docs/grand-exchange.md).
mkdir -p "$ROOT/world/data/eco"
chown -R rs09:rs09 "$ROOT/saves" "$ROOT/world/data/eco"
systemctl daemon-reload
systemctl enable --now rs09-world.service rs09-update.timer
if [ "$DASHBOARD" = true ]; then
    systemctl enable --now rs09-ge-dashboard.service
fi
sleep 5
systemctl --no-pager --lines=8 status rs09-world.service || true
