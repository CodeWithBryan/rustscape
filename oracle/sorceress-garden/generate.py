"""Unmodified Sorceress's Garden (content/minigame/sorceress: GardenObjectsPlugin with SqirkJuicePlugin, SqirkMakingDialogue
and OsmanDialogue, SorceressGardenObject, SorceressElementalNPC, SorceressApprenticePlugin and its dialogue,
DelMontyDialogue, SorcceresDialouge) over a recording world.

Java/Kotlin are the test oracle only. --check never rewrites the fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import shutil
import subprocess
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / "runs/sorceress-garden-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/minigame/sorceress/GardenObjectsPlugin.kt",
    "content/minigame/sorceress/SorceressGardenObject.java",
    "content/minigame/sorceress/SorceressElementalNPC.java",
    "content/minigame/sorceress/SorceressApprenticePlugin.java",
    "content/minigame/sorceress/SorceressApprenticeDialogue.java",
    "content/minigame/sorceress/DelMontyDialogue.java",
    "content/minigame/sorceress/SorcceresDialouge.java",
    "content/data/Quests.kt",
    "core/game/system/task/Pulse.java",
    "core/game/interaction/IntType.kt",
    "core/game/dialogue/FacialExpression.java",
    "core/api/ContentInterface.kt",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/PulseRunner.kt",
    "core/plugin/ClassScanner.kt",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged content/minigame/sorceress: GardenObjectsPlugin (defineListeners with every handler and "
    "its pulses, SqirkJuicePlugin, SqirkMakingDialogue, OsmanDialogue with every quest stage, the season, herb "
    "tables), SorceressGardenObject, SorceressElementalNPC (its definitions, configure, canTeleport, tick and "
    "sendTeleport pulse, getRespawnLocation), SorceressApprenticePlugin, SorceressApprenticeDialogue (teleport "
    "included), DelMontyDialogue and SorcceresDialouge, with Quests, Pulse, IntType, FacialExpression and "
    "ContentInterface, compiled with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact. The Skills "
    "constants are pinned text spliced into an adapter shell. ContentAPI (handleAutowalkDoor, hasRequirement), the "
    "Player (its inventory model, skills, interface manager, packet dispatch, properties, locks, saved global data, "
    "logout listeners, quest repository and dialogue interpreter), NPC and AbstractNPC (location and direction set "
    "by the driver, configure, the movement path, setWalks, the base tick recorded), the scenery and NPC definitions' "
    "handler maps, UseWithHandler, OptionHandler, InteractionListener's `on`, DialoguePlugin (the original npc, player "
    "and end bodies), ClassScanner.definePlugin, GameWorld's pulser, RegionManager.getLocalPlayers, DeathTask.isDead, "
    "CombatSwingHandler.isProjectileClipped, Projectile, PacketRepository's MinimapState and RandomFunction (RANDOM's "
    "nextInt answered from the case's declared draws) are recording adapters whose results come from declared case "
    "state; they are service inputs, not ports. The driver registers the classes as the class scan does, invokes the "
    "registered listener, option and use handlers with the case's player and node, opens and continues dialogues by "
    "key, runs the pulser's pending pulses once per \"pulses\" op in submission order, invokes the logout listeners, "
    "and constructs, places and ticks an elemental; no pulse runner, option dispatch, dialogue interpreter, NPC "
    "movement, line of sight, teleport, interface, live world or quest behaviour is established by this corpus."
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


def splices():
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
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
    jars = c.artifacts()
    std = next(p for p in jars if p.name.startswith("kotlin-stdlib-"))
    simple = artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                      [ROOT / "runs/pyramid-plunder-oracle/json-simple-1.1.1.jar", ROOT / "runs/rogues-den-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/pyramid-plunder-oracle/ConstLib-1.4.28.jar", ROOT / "runs/rogues-den-oracle/ConstLib-1.4.28.jar"])
    java, kotlin = [], []
    for name in UNMODIFIED:
        path = SERVER / name
        read(path)
        (java if name.endswith(".java") else kotlin).append(path)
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
        (java if target.suffix == ".java" else kotlin).append(target)
    compile_cp = os.pathsep.join(map(str, [std, simple, consts]))
    cp = os.pathsep.join(map(str, [classes, std, simple, consts]))
    run(["java", "-Xmx1g", "-cp", os.pathsep.join(map(str, jars)), "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler", "-no-stdlib",
         "-no-reflect", "-nowarn", "-jvm-target", "11", "-classpath", compile_cp, "-d", classes, *kotlin, *java])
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
    # The JVM may print option notices first; the version line is the one that names it.
    version = next(line for line in run(["java", "-version"]).stderr.decode().splitlines() if " version " in line)
    provenance = dict(format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(cases),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), sourceHashAlgorithm="sha256, CR removed",
                      kotlinCompiler="1.8.20", javaVersion=version, jvmFlags=JVM_FLAGS,
                      constants=dict(version=constants["version"], sha256=constants["sha256"]),
                      kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/sorceress-garden"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Sorceress's Garden fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Sorceress's Garden cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Sorceress's Garden cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
