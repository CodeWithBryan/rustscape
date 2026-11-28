#!/bin/bash
# Run as root INSIDE the game container, next to an unpacked bundle:
#   ./install.sh [BUNDLE_DIR]
# BUNDLE_DIR (default: this script's directory's parent) holds
#   rs09-server            the Linux binary
#   cache/                 the revision 530 cache (assets/cache)
#   world/                 the world directory (worldprops/default.conf, data/configs)
#   deploy/                this directory
# Safe to run again: saves are never touched, and an existing world
# configuration is kept.
set -euo pipefail

BUNDLE="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
ROOT=/opt/rs09

for needed in rs09-server cache world/worldprops/default.conf deploy/rs09-world.service; do
    [ -e "$BUNDLE/$needed" ] || { echo "bundle is missing $needed" >&2; exit 1; }
done

id rs09 >/dev/null 2>&1 || useradd --system --home-dir "$ROOT" --shell /usr/sbin/nologin rs09
mkdir -p "$ROOT/bin" "$ROOT/saves" "$ROOT/deploy"

systemctl stop rs09-world.service 2>/dev/null || true
install -m 755 "$BUNDLE/rs09-server" "$ROOT/bin/rs09-server"
rm -rf "$ROOT/cache.new" && cp -r "$BUNDLE/cache" "$ROOT/cache.new"
rm -rf "$ROOT/cache" && mv "$ROOT/cache.new" "$ROOT/cache"
if [ ! -e "$ROOT/world/worldprops/default.conf" ]; then
    cp -r "$BUNDLE/world" "$ROOT/world"
    # Friends are regular players, not administrators.
    sed -i 's/^noauth_default_admin = true/noauth_default_admin = false/' "$ROOT/world/worldprops/default.conf"
fi
install -m 755 "$BUNDLE/deploy/add-player.py" "$BUNDLE/deploy/rs09-update" "$ROOT/deploy/"
install -m 644 "$BUNDLE/deploy/starter.json" "$ROOT/deploy/"
install -m 644 "$BUNDLE/deploy/rs09-world.service" "$BUNDLE/deploy/rs09-update.service" "$BUNDLE/deploy/rs09-update.timer" /etc/systemd/system/
[ -e "$BUNDLE/RELEASE" ] && cp "$BUNDLE/RELEASE" "$ROOT/RELEASE"

# The server writes only under saves/.
chown -R rs09:rs09 "$ROOT/saves"
systemctl daemon-reload
systemctl enable --now rs09-world.service rs09-update.timer
sleep 5
systemctl --no-pager --lines=8 status rs09-world.service || true
