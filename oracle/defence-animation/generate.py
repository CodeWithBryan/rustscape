"""The unchanged Properties.updateDefenceAnimation (a defender's block animation).

The method's text is taken verbatim from the pinned Properties.java into an
adapter class holding the entity and the defenceAnimation field (with its
verbatim initialiser). Animation's constructors and create are verbatim; the
configuration keys are read from the pinned ItemConfigParser.kt and
NPCConfigParser.kt, and the slot constants from EquipmentContainer.java.
Entity, NPC, Player, Container, Item, ItemDefinition.getConfiguration(key,
fail) and NPCDefinition.getConfiguration(key) are adapters. A configuration
is absent, an Animation, or a value of another class; an item's definition can
be null. Java is the test oracle only; --check never updates the fixtures.
"""
import argparse
import hashlib
import importlib.util
import itertools
import json
import os
import pathlib
import re
import subprocess

R = pathlib.Path(__file__).resolve().parents[2]
H = pathlib.Path(__file__).resolve().parent
O = R / "runs/defence-animation-oracle"
S = R / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", R / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
# Only wield-requirements' pinned json-simple download is used from it.
wield_spec = importlib.util.spec_from_file_location("wield", R / "oracle/wield-requirements/generate.py")
w = importlib.util.module_from_spec(wield_spec)
wield_spec.loader.exec_module(w)


def requests():
    rows = []
    configs = [
        None,
        "text",
        {"id": 1156, "delay": 0, "priority": "HIGH"},
        {"id": 410, "delay": 0, "priority": "HIGH"},
        {"id": -1, "delay": 5, "priority": "LOW"},
        {"id": 2147483647, "delay": -2147483648, "priority": "VERY_HIGH"},
        {"id": 424, "delay": 3, "priority": "MID"},
    ]
    # The field's own initialiser, null (setDefenceAnimation(null)), another object.
    initials = ["default", None, {"id": 7, "delay": 1, "priority": "HIGH"}]
    # An NPC: the configuration replaces the field only when present.
    for initial in initials:
        for config in configs:
            rows.append(dict(kind="npc", initial=initial, npc=config))
    # A player: the shield slot, else the weapon slot, else 397. A slot is
    # empty, an item whose definition is null, or an item whose
    # configuration is one of the above.
    slots = [{"item": False}, {"item": True, "definition": False}] + [
        {"item": True, "definition": True, "config": cfg} for cfg in configs
    ]
    for initial in initials:
        for shield, weapon in itertools.product(slots, slots):
            rows.append(dict(kind="player", initial=initial, shield=shield, weapon=weapon))
    return rows


def generate(check):
    O.mkdir(parents=True, exist_ok=True)
    classes = O / "classes"
    classes.mkdir(exist_ok=True)
    java = []

    def adapter(name, text):
        p = O / "adapters" / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
        java.append(p)

    properties = c.read(S / "core/game/node/entity/impl/Properties.java")
    animation = c.read(S / "core/game/world/update/flag/context/Animation.java")
    equipment = c.read(S / "core/game/container/impl/EquipmentContainer.java")
    item_config = c.read(S / "core/game/system/config/ItemConfigParser.kt")
    npc_config = c.read(S / "core/game/system/config/NPCConfigParser.kt")
    field = re.search(r"private Animation defenceAnimation = [^;]*;", properties).group(0)
    item_key = re.search(r'const val DEFENCE_ANIMATION = ("[^"]+")', item_config).group(1)
    npc_key = re.search(r'const val DEFENCE_ANIMATION = ("[^"]+")', npc_config).group(1)
    slots = re.search(r"public static final int SLOT_HAT = [^;]*;", equipment).group(0)
    assert "SLOT_WEAPON = 3" in slots and "SLOT_SHIELD = 5" in slots
    adapter(
        "core/game/node/entity/impl/Properties.java",
        "package core.game.node.entity.impl;\n"
        "import core.game.container.Container;\n"
        "import core.game.container.impl.EquipmentContainer;\n"
        "import core.game.node.entity.Entity;\n"
        "import core.game.node.entity.npc.NPC;\n"
        "import core.game.node.entity.player.Player;\n"
        "import core.game.node.item.Item;\n"
        "import core.game.world.update.flag.context.Animation;\n"
        "import core.game.system.config.ItemConfigParser;\n"
        "import core.game.system.config.NPCConfigParser;\n"
        "public class Properties {\n"
        "private final Entity entity;\n"
        + field
        + "\npublic Properties(Entity entity){this.entity=entity;}\n"
        "public Animation getDefenceAnimation(){return defenceAnimation;}\n"
        "public void setDefenceAnimation(Animation a){defenceAnimation=a;}\n"
        + c.method(properties, "public void updateDefenceAnimation(")
        + "\n}\n",
    )
    adapter(
        "core/game/world/update/flag/context/Animation.java",
        "package core.game.world.update.flag.context;\n"
        "public class Animation {\n"
        "public final int id; public final int delay; public final Priority priority;\n"
        + c.method(animation, "public Animation(int id) {")
        + "\n"
        + c.method(animation, "public static Animation create(int id) {")
        + "\n"
        + c.method(animation, "public Animation(int id, int delay, Priority priority) {")
        + "\n}\n",
    )
    adapter(
        "core/game/world/update/flag/context/Priority.java",
        "package core.game.world.update.flag.context;public enum Priority{LOW,MID,HIGH,VERY_HIGH}",
    )
    adapter(
        "core/game/system/config/ItemConfigParser.java",
        "package core.game.system.config;public class ItemConfigParser{public static final String DEFENCE_ANIMATION="
        + item_key
        + ";}",
    )
    adapter(
        "core/game/system/config/NPCConfigParser.java",
        "package core.game.system.config;public class NPCConfigParser{public static final String DEFENCE_ANIMATION="
        + npc_key
        + ";}",
    )
    adapter(
        "core/cache/def/impl/ItemDefinition.java",
        "package core.cache.def.impl;public class ItemDefinition{"
        "public java.util.Map<String,Object> handlers=new java.util.HashMap<>();"
        '@SuppressWarnings("unchecked") public <V> V getConfiguration(String key, V fail){'
        "V object = (V) handlers.get(key); if (object == null) { return fail; } return object; }}",
    )
    adapter(
        "core/cache/def/impl/NPCDefinition.java",
        "package core.cache.def.impl;public class NPCDefinition{"
        "public java.util.Map<String,Object> handlers=new java.util.HashMap<>();"
        '@SuppressWarnings("unchecked") public <V> V getConfiguration(String key){return (V) handlers.get(key);}}',
    )
    adapter(
        "core/game/node/item/Item.java",
        "package core.game.node.item;public class Item{private final core.cache.def.impl.ItemDefinition definition;"
        "public Item(core.cache.def.impl.ItemDefinition d){definition=d;}"
        "public core.cache.def.impl.ItemDefinition getDefinition(){return definition;}}",
    )
    adapter(
        "core/game/container/Container.java",
        "package core.game.container;public class Container{private final core.game.node.item.Item[] items;"
        "public Container(int n){items=new core.game.node.item.Item[n];}"
        "public void replace(core.game.node.item.Item i,int slot){items[slot]=i;}"
        "public core.game.node.item.Item get(int slot){return items[slot];}}",
    )
    adapter(
        "core/game/container/impl/EquipmentContainer.java",
        "package core.game.container.impl;public class EquipmentContainer extends core.game.container.Container{"
        + slots
        + "public EquipmentContainer(){super(14);}}",
    )
    adapter("core/game/node/entity/Entity.java", "package core.game.node.entity;public abstract class Entity{}")
    adapter(
        "core/game/node/entity/npc/NPC.java",
        "package core.game.node.entity.npc;public class NPC extends core.game.node.entity.Entity{"
        "private final core.cache.def.impl.NPCDefinition definition=new core.cache.def.impl.NPCDefinition();"
        "public core.cache.def.impl.NPCDefinition getDefinition(){return definition;}}",
    )
    adapter(
        "core/game/node/entity/player/Player.java",
        "package core.game.node.entity.player;public class Player extends core.game.node.entity.Entity{"
        "private final core.game.container.impl.EquipmentContainer equipment="
        "new core.game.container.impl.EquipmentContainer();"
        "public core.game.container.impl.EquipmentContainer getEquipment(){return equipment;}}",
    )
    c.read(H / "DefenceAnimationOracle.java")
    java.append(H / "DefenceAnimationOracle.java")
    w.O = O
    jar = w.json_simple()
    c.read(R / "oracle/auth/json.lock.json")
    c.read(R / "oracle/wield-requirements/generate.py")
    cp = os.pathsep.join(map(str, [classes, jar]))
    c.run(["javac", "--release", "11", "-encoding", "UTF-8", "-cp", cp, "-d", classes, *java])
    cases = requests()
    data = "".join(json.dumps(row) + "\n" for row in cases).encode()
    exe = c.JAVA_HOME / "bin" / ("java.exe" if os.name == "nt" else "java") if c.JAVA_HOME else "java"
    p = subprocess.run(
        [str(exe), "-Dfile.encoding=UTF-8", "-cp", cp, "oracle.DefenceAnimationOracle"],
        cwd=R,
        input=data,
        capture_output=True,
        timeout=120,
    )
    assert p.returncode == 0, p.stderr.decode(errors="replace")
    rows = [json.loads(line) for line in p.stdout.splitlines() if line]
    assert len(rows) == len(cases)
    assert all({k: v for k, v in row.items() if k != "expected"} == case for row, case in zip(rows, cases))
    fixture = "".join(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n" for row in rows).encode()
    c.read(pathlib.Path(__file__))
    provenance = dict(
        format=1,
        upstream=json.loads(c.read(R / "upstream.lock.json")),
        sources=dict(sorted(c.SOURCES.items())),
        caseCount=len(rows),
        fixtureSha256=hashlib.sha256(fixture).hexdigest(),
        scope=(
            "Properties.updateDefenceAnimation verbatim from the pinned source with the defenceAnimation "
            "field's initialiser, Animation's (int) and (int, int, Priority) constructors and create(int) "
            "verbatim, and the two DEFENCE_ANIMATION keys and the SLOT_SHIELD/SLOT_WEAPON constants read "
            "from the pinned sources. Entity, NPC, Player, Container, Item and the two definitions' "
            "getConfiguration are adapters (the item's with the original's null fallback). Compares the "
            "resulting animation's id, delay, priority and identity (the configured object, a new object, "
            "or the field's previous object) and the exception class."
        ),
    )
    folder = R / "fixtures/defence-animation"
    folder.mkdir(exist_ok=True)
    if check:
        assert (folder / "oracle.jsonl").read_bytes() == fixture, "fixture differs"
        assert json.loads((folder / "provenance.json").read_text()) == provenance, "provenance differs"
    else:
        (folder / "oracle.jsonl").write_bytes(fixture)
        (folder / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(len(rows), "updateDefenceAnimation cases reproduced" if check else "updateDefenceAnimation cases generated")


if __name__ == "__main__":
    a = argparse.ArgumentParser(description=__doc__)
    a.add_argument("--check", action="store_true")
    a.add_argument("--java-home", type=pathlib.Path)
    args = a.parse_args()
    c.JAVA_HOME = args.java_home or (
        pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None
    )
    generate(args.check)
