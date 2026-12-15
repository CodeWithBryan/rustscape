"""The dungeon entrance handlers (EdgevilleNodePlugin and WildernessInterfacePlugin, ...) over a recording world.

Every class named in UNMODIFIED is compiled unchanged. Java/Kotlin are the test oracle only. --check never rewrites
the fixture.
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
RUN = ROOT / "runs/dungeon-entrances-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/misthalin/edgeville/handlers/EdgevilleNodePlugin.java",
    "content/region/wilderness/handlers/WildernessInterfacePlugin.java",
    "content/region/misthalin/varrock/handlers/VarrockInteractionListener.kt",
    "content/region/misthalin/lumbridge/handlers/LumbridgeSwampHoleListener.kt",
    "content/region/asgarnia/taverley/handlers/TaverleyDungeonListeners.kt",
    "content/region/desert/handlers/KalphiteEntranceHandler.java",
    "content/region/karamja/brimhaven/handlers/SanibochPlugin.java",
    "content/region/karamja/handlers/KaramjaListeners.kt",
    "core/game/interaction/IntType.kt",
    "core/game/dialogue/DialogueAction.java",
    "core/game/dialogue/FacialExpression.java",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/component/Component.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/global/action/ClimbActionHandler.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/node/Node.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/impl/ForceMovement.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/player/link/InterfaceManager.java",
    "core/game/node/entity/player/link/audio/Audio.kt",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/world/map/Location.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "core/game/interaction/InteractionListener.kt",
    "content/region/misthalin/varrock/dialogue/KnockAtBankDoor.kt",
    "core/game/node/item/Item.java",
    "core/game/container/Container.java",
    "core/game/node/entity/player/link/SavedData.java",
    "core/game/node/entity/player/link/GlobalData.java",
    "core/game/node/entity/player/link/PacketDispatch.java",
    "core/game/node/entity/impl/Properties.java",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/game/system/task/Pulse.java",
    "core/game/world/GameWorld.kt",
    "core/cache/def/impl/NPCDefinition.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/interaction/Script.kt",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged EdgevilleNodePlugin (the rosebushes, the trapdoor 26933/26934, 12265/12266 and the Edgeville Dungeon "
    "wilderness gates 29319/29320), WildernessInterfacePlugin (the wilderness warning 382: its handle, handleGate "
    "and handleDitch), and the InteractionListener classes VarrockInteractionListener, LumbridgeSwampHoleListener "
    "and TaverleyDungeonListeners (every registration and lambda), KalphiteEntranceHandler (its rope UseWithHandler on "
    "3827/23609 and its climb handlers), SanibochPlugin (Saniboch's \"pay\" option) and KaramjaListeners (the "
    "Karamja volcano's pot hole and rope, the pineapple plants, the banana tree and the palm tree's queued script), compiled with Kotlin 1.8.20/JDK 11 against ConstLib 1.4.28. SceneryDefinition's handler map, "
    "ComponentDefinition.put, ContentAPI's sendMessage, setVarp, playAudio, handleAutowalkDoor, getUsedOption, replaceScenery, "
    "openInterface, the dialogue senders, addDialogueAction, inInventory, openDialogue and freeSlots, InteractionListener.on, "
    "UseWithHandler.addHandler, NPCDefinition's handler map, the interpreter's open, the player's lock, the inventory's "
    "remove, ContentAPI's hasSpaceFor, addItem, animate, lock, face, queueScript (the script kept and run by the "
    "driver's \"script\" operations at a stage), delayScript, stopExecuting, getPathableRandomLocalCoordinate (the "
    "case's tile) and produceGroundItem, the world pulser (which records the submit and runs the pulse's first cycle at once), "
    "the saved global data's rope flag, the packet dispatch's strings, the teleport location, the inventory's add, "
    "ClimbActionHandler's climb and climbLadder, SceneryBuilder's replace and timed replace (which write the new id "
    "into the case's declared objects), ForceMovement.run with setEndAnimation, the interface manager's openComponent "
    "and close, and Player's location (the case's), animate and attributes are recording adapters whose answers come "
    "from declared case state; they are service inputs, not ports. The driver registers each class as ClassScanner "
    "does, calls handle with a scenery of the id, tile and rotation an operation names, presses a button of a "
    "registered component plugin, runs a listener class's defineListeners and invokes the lambda registered under a "
    "type, id and option (and a dialogue action it added), moves the player and sets a scenery attribute as another class would. No option "
    "dispatch, door walk, climb, interface, forced movement, sound or scenery replacement in a world is established "
    "by this corpus."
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
    jars = c.artifacts()
    std = next(p for p in jars if p.name.startswith("kotlin-stdlib-"))
    simple = artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                      [ROOT / "runs/entrana-oracle/json-simple-1.1.1.jar", ROOT / "runs/guild-doors-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/entrana-oracle/ConstLib-1.4.28.jar", ROOT / "runs/guild-doors-oracle/ConstLib-1.4.28.jar"])
    java, kotlin = [], []
    for name in UNMODIFIED:
        path = SERVER / name
        read(path)
        (java if name.endswith(".java") else kotlin).append(path)
    for name in OBSERVED:
        read(SERVER / name)
    spliced = {}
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
    version = next(line for line in run(["java", "-version"]).stderr.decode().splitlines() if " version " in line)
    provenance = dict(format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(cases),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), sourceHashAlgorithm="sha256, CR removed",
                      kotlinCompiler="1.8.20", javaVersion=version, jvmFlags=JVM_FLAGS,
                      constants=dict(version=constants["version"], sha256=constants["sha256"]),
                      kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/dungeon-entrances"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Dungeon entrance fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original dungeon entrance cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original dungeon entrance cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
