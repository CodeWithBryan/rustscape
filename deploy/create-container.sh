#!/bin/bash
# Run as root ON THE PROXMOX HOST. Creates an unprivileged Ubuntu 24.04
# container for the world and installs a bundle in it:
#   ./create-container.sh ADDRESS/PREFIX GATEWAY BUNDLE.tar.gz [VMID]
# e.g. ./create-container.sh 203.0.113.15/24 203.0.113.1 rs09-bundle.tar.gz
#   or ./create-container.sh 203.0.113.15 like:210 rs09-bundle.tar.gz
# Optional environment: BRIDGE (vmbr0), STORAGE (local-lvm), TEMPLATE_STORAGE
# (local), CORES (2), MEMORY (4096 MB: the world holds about 2.3 GB),
# DISK (8 GB), HOSTNAME_ (rs09).
# It refuses to run if the address answers a ping or the VMID exists, and
# changes nothing else on the host.
set -euo pipefail

ADDRESS="${1:?ADDRESS/PREFIX}"
GATEWAY="${2:?GATEWAY}"
BUNDLE="${3:?BUNDLE.tar.gz}"
VMID="${4:-$(pvesh get /cluster/nextid)}"

# GATEWAY may be like:VMID: the bridge, gateway, prefix and root disk storage
# are then read from that existing container's configuration.
if [[ "$GATEWAY" == like:* ]]; then
    MODEL="$(pct config "${GATEWAY#like:}")"
    NET="$(grep '^net0:' <<<"$MODEL")"
    BRIDGE="${BRIDGE:-$(grep -o 'bridge=[^,]*' <<<"$NET" | cut -d= -f2)}"
    PREFIX="$(grep -o 'ip=[^,]*' <<<"$NET" | cut -d/ -f2)"
    STORAGE="${STORAGE:-$(grep '^rootfs:' <<<"$MODEL" | awk '{print $2}' | cut -d: -f1)}"
    GATEWAY="$(grep -o 'gw=[^,]*' <<<"$NET" | cut -d= -f2)"
    [[ "$ADDRESS" == */* ]] || ADDRESS="$ADDRESS/$PREFIX"
    [ -n "$GATEWAY" ] && [ -n "$PREFIX" ] || { echo "that container has no static net0 to copy" >&2; exit 1; }
fi
[[ "$ADDRESS" == */* ]] || { echo "ADDRESS needs a /PREFIX" >&2; exit 1; }
BRIDGE="${BRIDGE:-vmbr0}"
STORAGE="${STORAGE:-local-lvm}"
TEMPLATE_STORAGE="${TEMPLATE_STORAGE:-local}"
echo "Creating container $VMID: $ADDRESS via $GATEWAY on $BRIDGE, root disk on $STORAGE"

[ -f "$BUNDLE" ] || { echo "no bundle at $BUNDLE" >&2; exit 1; }
if pct status "$VMID" >/dev/null 2>&1 || qm status "$VMID" >/dev/null 2>&1; then
    echo "VMID $VMID already exists" >&2; exit 1
fi
if ping -c 2 -W 1 "${ADDRESS%/*}" >/dev/null 2>&1; then
    echo "${ADDRESS%/*} answers a ping: it is in use" >&2; exit 1
fi

pveam update >/dev/null
TEMPLATE="$(pveam available --section system | awk '{print $2}' | grep '^ubuntu-24.04-standard' | sort | tail -1)"
[ -n "$TEMPLATE" ] || { echo "no Ubuntu 24.04 template offered" >&2; exit 1; }
pveam list "$TEMPLATE_STORAGE" | grep -q "$TEMPLATE" || pveam download "$TEMPLATE_STORAGE" "$TEMPLATE"

pct create "$VMID" "$TEMPLATE_STORAGE:vztmpl/$TEMPLATE" \
    --hostname "${HOSTNAME_:-rs09}" \
    --unprivileged 1 --features nesting=1 \
    --cores "${CORES:-2}" --memory "${MEMORY:-4096}" --swap 512 \
    --rootfs "$STORAGE:${DISK:-8}" \
    --net0 "name=eth0,bridge=$BRIDGE,ip=$ADDRESS,gw=$GATEWAY" \
    --onboot 1
pct start "$VMID"
sleep 5

pct push "$VMID" "$BUNDLE" /root/rs09-bundle.tar.gz
pct exec "$VMID" -- bash -c 'mkdir -p /root/rs09-bundle && tar -xzf /root/rs09-bundle.tar.gz -C /root/rs09-bundle && bash /root/rs09-bundle/deploy/install.sh /root/rs09-bundle && rm -rf /root/rs09-bundle /root/rs09-bundle.tar.gz'
echo "Container $VMID is up at ${ADDRESS%/*}: game TCP 43594, WebSocket 43595."
