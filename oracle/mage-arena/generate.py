"""The Mage Arena classes over a recording world.

The classes are compiled unchanged. Java is the test oracle only. --check never rewrites the fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / "runs/mage-arena-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/minigame/magearena/ChamberGuardianDialogue.java",
    "content/minigame/magearena/KolodionDialogue.java",
    "content/minigame/magearena/KolodionNPC.java",
    "content/minigame/magearena/KolodionSession.java",
    "content/minigame/magearena/LundailDialogue.java",
    "content/minigame/magearena/MageArenaNPC.java",
    "content/minigame/magearena/MageArenaPlugin.java",
    "content/minigame/magearena/MageArenaZone.java",
    "content/data/GodType.java",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "content/global/skill/agility/AgilityHandler.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/global/action/PickupHandler.kt",
    "core/game/interaction/OptionHandler.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/player/link/ActivityData.java",
    "core/game/node/entity/player/link/SpellBookManager.java",
    "core/game/node/item/GroundItemManager.java",
    "core/game/world/map/zone/MapZone.java",
    "core/game/world/map/zone/ZoneBuilder.java",
    "core/plugin/ClassScanner.kt",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged MageArenaPlugin, MageArenaZone, KolodionSession, KolodionNPC (with its swing handler and "
    "KolodionType), MageArenaNPC, KolodionDialogue, LundailDialogue, ChamberGuardianDialogue and GodType, compiled "
    "with javac (JDK 11), with StringUtils.formatDisplayName spliced from the original. Player (saved activity "
    "data, containers, attributes, extensions, zone monitor), NPC/AbstractNPC/Entity (locks, animator, combat pulse, "
    "properties' spells, impact handler, chat), the definitions' handler maps, DialoguePlugin/DialogueInterpreter, "
    "GroundItemManager, PickupHandler, AgilityHandler, MapZone/ZoneBuilder, ClassScanner.definePlugin, SpellBook, "
    "MagicSwingHandler.impact, GameWorld (pulser, settings name) and RandomFunction.random(int) (declared draws) "
    "are recording adapters whose answers come from declared case state; they are service inputs, not ports. The "
    "driver runs the registration, the plugin's handle, isWalk and getDestination, kept DialogueActions, the "
    "submitted pulses' pulse() as the pulser would, the zone's leave and continueAttack, the session's create, "
    "start and close, the NPC classes' hooks and the dialogues' open and handle. No pulse scheduling, combat, "
    "spell casting, NPC spawning, ground item, zone membership or interface in a world is established here."
)


def artifact(lock, name, candidates):
    target = RUN / name
    def valid(path):
        return path.is_file() and path.stat().st_size == lock["size"] and hashlib.sha256(path.read_bytes()).hexdigest() == lock["sha256"]
    if not valid(target):
        for other in candidates:
            if valid(other):
                shutil.copyfile(other, target)
                break
        else:
            with urllib.request.urlopen(lock["url"], timeout=60) as response:
                data = response.read(lock["size"] + 1)
            if len(data) != lock["size"] or hashlib.sha256(data).hexdigest() != lock["sha256"]:
                raise RuntimeError(f"{name} differs from its pin")
            target.write_bytes(data)
    return target


def generate(check):
    lock = json.loads(read(ROOT / "upstream.lock.json"))
    for part in ["server", "client"]:
        path = ROOT / "reference" / part
        if run(["git", "-C", path, "rev-parse", "HEAD"]).stdout.decode().strip() != lock[part]["commit"]:
            raise RuntimeError("Reference pin differs")
        run(["git", "-C", path, "diff", "--quiet", "HEAD", "--"])
    RUN.mkdir(parents=True, exist_ok=True)
    classes = RUN / "classes"
    if classes.exists():
        shutil.rmtree(classes)
    classes.mkdir()
    simple = artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                      [ROOT / "runs/fishing-trawler-oracle/json-simple-1.1.1.jar", ROOT / "runs/slayer-entrances-oracle/json-simple-1.1.1.jar",
                       ROOT / "runs/entrana-oracle/json-simple-1.1.1.jar"])
    java = []
    for name in UNMODIFIED:
        read(SERVER / name)
        java.append(SERVER / name)
    for name in OBSERVED:
        read(SERVER / name)
    strings = read(SERVER / "core/tools/StringUtils.java")
    spliced = {"/* FORMAT_DISPLAY_NAME */": c.method(strings, "public static String formatDisplayName(String name)")}
    staged = RUN / "adapters"
    if staged.exists():
        shutil.rmtree(staged)
    for path in sorted((HERE / "adapters").rglob("*.java")):
        text = read(path)
        for token, value in spliced.items():
            text = text.replace(token, value)
        target = staged / path.relative_to(HERE / "adapters")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")
        java.append(target)
    cp = os.pathsep.join(map(str, [classes, simple]))
    run(["javac", "--release", "11", "-nowarn", "-encoding", "UTF-8", "-cp", cp, "-d", classes, *java])
    cases = corpus.requests()
    source = RUN / "input.jsonl"
    source.write_text("".join(json.dumps(x) + "\n" for x in cases), encoding="utf-8", newline="\n")
    exe = c.JAVA_HOME / "bin" / ("java.exe" if os.name == "nt" else "java") if c.JAVA_HOME else "java"
    with source.open("rb") as stdin:
        p = subprocess.run(list(map(str, [exe, *JVM_FLAGS, "-cp", cp, "oracle.Oracle"])), cwd=ROOT, stdin=stdin, capture_output=True, timeout=600)
    if p.returncode:
        raise RuntimeError(p.stderr.decode(errors="replace"))
    out = [json.loads(line) for line in p.stdout.splitlines() if line]
    assert len(out) == len(cases)
    data = "".join(json.dumps(x, sort_keys=True, separators=(",", ":"), ensure_ascii=True) + "\n" for x in out).encode()
    for module in sorted(HERE.glob("*.py")):
        read(module)
    read(ROOT / "oracle/login/generate.py")
    version = next(line for line in run(["java", "-version"]).stderr.decode().splitlines() if " version " in line)
    provenance = dict(format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(cases),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), sourceHashAlgorithm="sha256, CR removed",
                      javaVersion=version, jvmFlags=JVM_FLAGS, kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/mage-arena"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Mage arena fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original mage arena cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original mage arena cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
