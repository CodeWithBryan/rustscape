"""Unmodified DemonSlayerCutscene, WallyCutscenePlugin and GypsyArisDialogue over a recording world.

Java is the test oracle only. --check never rewrites the fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / "runs/demon-slayer-cutscene-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("summoning_generate", ROOT / "oracle/summoning/generate.py")
summoning = importlib.util.module_from_spec(spec)
spec.loader.exec_module(summoning)
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/misthalin/varrock/quest/demonslayer/DemonSlayerCutscene.java",
    "content/region/misthalin/varrock/quest/demonslayer/WallyCutscenePlugin.java",
    "content/region/misthalin/varrock/quest/demonslayer/GypsyArisDialogue.java",
    "core/game/system/task/Pulse.java",
    "core/plugin/Plugin.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java",
    "content/region/misthalin/varrock/quest/demonslayer/DSCutsceneTrigger.kt",
    "core/game/activity/ActivityPlugin.java",
    "core/game/activity/CutscenePlugin.java",
    "core/game/activity/ActivityManager.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/Entity.java",
    "core/game/world/map/Location.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/net/packet/context/CameraContext.java",
    "core/game/world/repository/Repository.kt",
    "core/game/container/Container.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/api/ContentAPI.kt",
]
JVM_FLAGS = ["-Xmx512m", "-Djava.awt.headless=true", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US",
             "-Duser.variant="]
SCOPE = (
    "Complete unchanged DemonSlayerCutscene.java (the cutscene's overrides, DarkWizardNPC, DelrithNPC, "
    "DelrithDialoguePlugin with its banishing pulse and DenathDialogue with its summoning pulse), "
    "WallyCutscenePlugin.java and GypsyArisDialogue.java (every quest stage's branch, the Wally cutscene's lines and "
    "both of its pulses), with Pulse and Plugin, compiled with javac --release 11. DemonSlayer's INCANTATIONS, "
    "getIncantation and both generateIncantation methods and Animation's one-argument constructor and create are "
    "pinned text spliced verbatim; Collections.shuffle is the JDK's random-access body, transcribed, over a generator "
    "answering the case's draws; DialoguePlugin's init, npc, player, options, sendDialogue and end, CutscenePlugin's "
    "getNPCS, NPC.create's body, AbstractNPC's newInstance and forId, Container.remove(Item...)'s loop and Location.kt's "
    "transform and getDistance are the original's bodies, transcribed. The activity framework members the cutscenes "
    "call (CutscenePlugin.start, end and stop, setRegionBase, registerRegion, MapZone's enter, leave and "
    "locationUpdate), DynamicRegion.create (the region's id is the case's), ActivityManager.start, the dialogue "
    "interpreter (open answers the case's \"opens\"; an entity line of a null entity fails), DialoguePlugin.close, the "
    "entities' face, faceLocation, setDirection, lock, unlock, animate, sendChat, attributes, locks, walking queue, "
    "teleport location, autocast spell and combat pulse, Pathfinder.find and Path.walk, the NPCs' init, tick, "
    "setWalks, transform, reTransform, clear, moveStep, respawn, skills and finalizeDeath, Repository.findNPC, "
    "SceneryBuilder.add and replace, the interfaces, the inventory and equipment, ContentAPI's setVarp, the quest's "
    "getStage, start and finish and the camera and minimap packets are recording adapters; they are service inputs, "
    "not ports. DSCutsceneTrigger (Kotlin) is not compiled here: world::demon_slayer transcribes it and the live "
    "scenario walks it. The pulser records each submitted pulse's class, delay and node checks and keeps it; the "
    "driver calls a kept pulse's pulse() directly, not Pulse.update(): no tick timing is established here. After "
    "every operation the driver reads the cutscene's NPC list, delrith and stoneTable, the dialogue's npc, cutscene, "
    "wally, quest, counter and incantation fields and the player's attributes by reflection."
)


def splices():
    animation = read(SERVER / "core/game/world/update/flag/context/Animation.java")
    quest = read(SERVER / "content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java")
    return {
        "/* ANIMATION_ID */": c.method(animation, "public Animation(int id)"),
        "/* ANIMATION_CREATE */": c.method(animation, "public static Animation create(int id)"),
        "/* INCANTATIONS */": c.method(quest, "private static final String[] INCANTATIONS") + ";",
        "/* GET_INCANTATION */": c.method(quest, "public static String getIncantation(final Player player)"),
        "/* GENERATE_INCANTATION_PLAYER */": c.method(quest, "public static String generateIncantation(final Player player)"),
        "/* GENERATE_INCANTATION */": c.method(quest, "private final static String generateIncantation()"),
    }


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
    summoning.RUN = RUN
    simple = summoning.artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                                [ROOT / "runs/summoning-oracle/json-simple-1.1.1.jar", ROOT / "runs/fluffy-cutscene-oracle/json-simple-1.1.1.jar",
                                 ROOT / "runs/crafting-jewellery-oracle/json-simple-1.1.1.jar"])
    java = []
    for name in UNMODIFIED:
        read(SERVER / name)
        java.append(SERVER / name)
    for name in OBSERVED:
        read(SERVER / name)
    spliced = splices()
    staged = RUN / "adapters"
    if staged.exists():
        shutil.rmtree(staged)
    for path in sorted((HERE / "adapters").rglob("*")):
        if not path.is_file():
            continue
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
        p = subprocess.run(list(map(str, [exe, *JVM_FLAGS, "-cp", cp, "oracle.Oracle"])), cwd=ROOT, stdin=stdin,
                           capture_output=True, timeout=600)
    if p.returncode:
        raise RuntimeError(p.stderr.decode(errors="replace"))
    out = [json.loads(line) for line in p.stdout.splitlines() if line]
    assert len(out) == len(cases)
    data = "".join(json.dumps(x, sort_keys=True, separators=(",", ":"), ensure_ascii=True) + "\n" for x in out).encode()
    for module in sorted(HERE.glob("*.py")):
        read(module)
    read(ROOT / "oracle/login/generate.py")
    read(ROOT / "oracle/summoning/generate.py")
    version = next(line for line in run(["java", "-version"]).stderr.decode().splitlines() if " version " in line)
    provenance = dict(format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(cases),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), sourceHashAlgorithm="sha256, CR removed",
                      javaVersion=version, jvmFlags=JVM_FLAGS, kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/demon-slayer-cutscene"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Demon Slayer cutscene fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Demon Slayer cutscene cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Demon Slayer cutscene cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    summoning.c.JAVA_HOME = c.JAVA_HOME
    generate(args.check)
