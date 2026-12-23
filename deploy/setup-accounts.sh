#!/bin/bash
# Run as root INSIDE the game container: turns on password accounts.
#   ./setup-accounts.sh [WORLD_CONF] [SCHEMA]
# WORLD_CONF defaults to /opt/rs09/world/worldprops/default.conf and SCHEMA
# to accounts-schema.sql next to this script (the original's
# Server/db_exports/global.sql, as fixtures/sql/schema.sql).
#
# It installs MariaDB when it is missing, creates the original's `global`
# database from that schema (once), adds a unique index on members.username
# (a hosting safeguard the original schema lacks: two creates of one name at
# the same moment cannot both insert), creates a local `rs09` database user
# with a random password, and sets in WORLD_CONF
#   use_auth = true, persist_accounts = true and the [database] fields,
# so the server uses the original's production login: an account must be
# created first (the client's title screen, "Create Account"), and its
# password is checked with BCrypt on every login. Safe to run again: an
# existing database and its accounts are kept; the database password is
# replaced and written to WORLD_CONF again. Restart rs09-world afterwards.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
CONF="${1:-/opt/rs09/world/worldprops/default.conf}"
SCHEMA="${2:-$HERE/accounts-schema.sql}"
[ -e "$CONF" ] || { echo "no world configuration at $CONF" >&2; exit 1; }
[ -e "$SCHEMA" ] || { echo "no account schema at $SCHEMA" >&2; exit 1; }

# Every key must be there before anything changes (the database password
# is only replaced once it can be written back).
for key in use_auth persist_accounts database_name database_username database_password database_address; do
    grep -Eq "^$key[[:space:]]*=" "$CONF" || { echo "missing $key in $CONF" >&2; exit 1; }
done

if ! command -v mariadbd >/dev/null 2>&1 && ! command -v mysqld >/dev/null 2>&1; then
    apt-get update
    DEBIAN_FRONTEND=noninteractive apt-get install -y mariadb-server
fi
if command -v systemctl >/dev/null 2>&1 && [ -d /run/systemd/system ]; then
    systemctl enable --now mariadb.service
fi
SQL="$(command -v mariadb || command -v mysql)"
# Root reaches the server over its socket (unix_socket authentication).
for _ in $(seq 1 30); do "$SQL" -uroot -e 'SELECT 1' >/dev/null 2>&1 && break; sleep 1; done
"$SQL" -uroot -e 'SELECT 1' >/dev/null

if [ -z "$("$SQL" -uroot -N -e "SHOW DATABASES LIKE 'global'")" ]; then
    "$SQL" -uroot < "$SCHEMA"
    echo "created the account database"
else
    echo "keeping the existing account database"
fi
if [ -z "$("$SQL" -uroot -N -e "SELECT 1 FROM information_schema.statistics WHERE table_schema = 'global' AND table_name = 'members' AND index_name = 'members_username'")" ]; then
    "$SQL" -uroot global -e 'ALTER TABLE members ADD UNIQUE KEY members_username (username)' || {
        echo "could not add the unique username index; duplicate names:" >&2
        "$SQL" -uroot global -e 'SELECT username, COUNT(*) FROM members GROUP BY username HAVING COUNT(*) > 1' >&2
        exit 1
    }
fi

# The configuration is about to hold a credential: restrict it first.
if id rs09 >/dev/null 2>&1; then
    chown root:rs09 "$CONF"
fi
chmod 640 "$CONF"

PASSWORD="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
"$SQL" -uroot <<EOF
CREATE USER IF NOT EXISTS 'rs09'@'127.0.0.1' IDENTIFIED BY '$PASSWORD';
ALTER USER 'rs09'@'127.0.0.1' IDENTIFIED BY '$PASSWORD';
GRANT SELECT, INSERT, UPDATE, DELETE ON global.* TO 'rs09'@'127.0.0.1';
FLUSH PRIVILEGES;
EOF

set_key() {
    if grep -Eq "^$1[[:space:]]*=" "$CONF"; then
        sed -i -E "s|^$1[[:space:]]*=.*|$1 = $2|" "$CONF"
    else
        echo "missing $1 in $CONF" >&2
        exit 1
    fi
}
set_key use_auth true
set_key persist_accounts true
set_key database_name '"global"'
set_key database_username '"rs09"'
set_key database_password "\"$PASSWORD\""
set_key database_address '"127.0.0.1"'
echo "password accounts on in $CONF; restart rs09-world"
