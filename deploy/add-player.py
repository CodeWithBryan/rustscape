#!/usr/bin/env python3
"""Give a character a save that starts in Lumbridge with the tutorial done.

A new character starts on Tutorial Island, and the tutorial is not ported:
without the `tutorial:complete` attribute its hits miss and its experience
is capped. Run this once per friend BEFORE their first login (or while they
are logged out):

    add-player.py NAME [--saves /opt/rs09/saves] [--force]

It copies starter.json (a save the server itself wrote for a new character)
to <saves>/players/<name>.json, moves it to Lumbridge and adds the attribute.
An existing save is only patched (location is kept) unless --force is given.
"""
import argparse
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LUMBRIDGE = "3222,3218,0"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("name")
    parser.add_argument("--saves", default="/opt/rs09/saves")
    parser.add_argument("--starter", default=os.path.join(HERE, "starter.json"))
    parser.add_argument("--force", action="store_true", help="replace an existing save")
    args = parser.parse_args()

    # The server's file name: lower case, spaces as underscores.
    name = args.name.strip().lower().replace(" ", "_")
    if not re.fullmatch(r"[a-z0-9_]{1,12}", name):
        sys.exit("names are 1-12 letters, digits, spaces or underscores")

    players = os.path.join(args.saves, "players")
    os.makedirs(players, exist_ok=True)
    path = os.path.join(players, name + ".json")
    existing = os.path.exists(path) and not args.force
    with open(path if existing else args.starter, encoding="utf-8") as file:
        save = json.load(file)

    if not existing:
        save["core_data"]["location"] = LUMBRIDGE
    attributes = save.setdefault("attributes", [])
    if not any(a.get("key") == "tutorial:complete" for a in attributes):
        attributes.append({"key": "tutorial:complete", "type": "bool", "value": True})

    temporary = path + ".tmp"
    with open(temporary, "w", encoding="utf-8") as file:
        json.dump(save, file, separators=(",", ":"))
    os.replace(temporary, path)
    # Run as root, the save must still belong to the server's user.
    owner = os.stat(args.saves)
    if hasattr(os, "chown") and os.geteuid() == 0:
        os.chown(players, owner.st_uid, owner.st_gid)
        os.chown(path, owner.st_uid, owner.st_gid)
    print(("patched " if existing else "created ") + path)


if __name__ == "__main__":
    main()
