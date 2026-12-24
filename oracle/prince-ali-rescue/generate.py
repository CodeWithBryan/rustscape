"""Unmodified Prince Ali Rescue content outside its quest class (TollGateOptionPlugin, BorderGuardDialogue,
PrinceAliRescuePlugin, WigDyePlugin, LadyKeliNPC, LadyKeliDialogue, PrinceAliDialogue, AggieDialogue and
RopeOnLadyKeli) over a recording world.

Java/Kotlin are the test oracle only. --check never rewrites the fixture.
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
RUN = ROOT / "runs/prince-ali-rescue-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/desert/handlers/TollGateOptionPlugin.java",
    "content/region/desert/alkharid/dialogue/BorderGuardDialogue.java",
    "content/region/desert/alkharid/quest/princealirescue/PrinceAliRescuePlugin.java",
    "content/region/desert/alkharid/quest/princealirescue/WigDyePlugin.java",
    "content/region/desert/alkharid/quest/princealirescue/LadyKeliNPC.java",
    "content/region/desert/alkharid/quest/princealirescue/LadyKeliDialogue.java",
    "content/region/misthalin/draynor/dialogue/PrinceAliDialogue.java",
    "content/region/misthalin/draynor/dialogue/AggieDialogue.java",
    "content/global/handlers/item/withnpc/RopeOnLadyKeli.kt",
    "content/data/Quests.kt",
    "core/game/system/task/Pulse.java",
    "core/game/system/command/sets/StatAttributeKeys.kt",
    "core/game/interaction/IntType.kt",
    "core/game/dialogue/FacialExpression.java",
    "core/api/ContentInterface.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/container/Container.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/impl/GameAttributes.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/player/link/quest/Quest.java",
    "core/game/node/entity/player/link/quest/QuestRepository.java",
    "core/game/node/item/GroundItemManager.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/map/RegionManager.kt",
    "core/game/world/repository/Repository.kt",
    "core/plugin/ClassScanner.kt",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged TollGateOptionPlugin (newInstance, handle with both options at every quest band, with and without the "
    "toll), BorderGuardDialogue (open with and without a gate, from every tile its locations name, every stage and "
    "button), PrinceAliRescuePlugin (newInstance, handle on 925, 2881 at every stage with and without Lady Keli gone "
    "and the key, 4639, getDestination from each guard tile), WigDyePlugin (newInstance and handle), LadyKeliNPC "
    "(newInstance, construct, isHidden by the keli-gone tick, getWalkRadius, getIds), LadyKeliDialogue, "
    "PrinceAliDialogue (its disguise hand-over, transforms and both pulses run to completion) and AggieDialogue "
    "(every branch: skin paste, the three dyes, the fine) and RopeOnLadyKeli (defineListeners and the rope at every "
    "stage band), with Quests, Pulse, StatAttributeKeys, IntType, FacialExpression and ContentInterface, compiled "
    "with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact. The Player (inventory model, packet "
    "dispatch, attributes, quest repository, dialogue interpreter, location), NPC and AbstractNPC (id, location, "
    "transform, setInvisible, sendChat, animate, faceLocation, the combat pulse's attack), the scenery and NPC "
    "definitions' handler maps, UseWithHandler, OptionHandler (its null getDestination), InteractionListener's "
    "onUseWith, DialoguePlugin (the original npc, player, options and end bodies), DialogueInterpreter, Quest's "
    "getStage and monotonic setStage, the ContentAPI members the classes call (handleAutowalkDoor, getQuestStage, "
    "setQuestStage, sendDialogue and sendMessage recorded; getAttribute, setAttribute, removeItem and getWorldTicks "
    "as original text), GameWorld (pulser, ticks, settings name), RegionManager.getObject and getLocalNPCs, "
    "Repository.findNPC and GroundItemManager.create are recording adapters whose results come from declared case "
    "state; they are service inputs, not ports. The driver registers the classes as the class scan does, invokes "
    "the registered option, destination, use and listener handlers with the case's player and node, opens and "
    "continues dialogues by key, and runs the pulser's pending pulses in rounds. No option dispatch, door walk, "
    "dialogue interpreter, NPC rendering or movement, combat, ground item, live world or quest framework behaviour "
    "is established by this corpus."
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
    staged = RUN / "adapters"
    if staged.exists():
        shutil.rmtree(staged)
    for path in sorted((HERE / "adapters").rglob("*")):
        if not path.is_file():
            continue
        text = read(path)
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
    folder = ROOT / "fixtures/prince-ali-rescue"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Prince Ali Rescue fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Prince Ali Rescue cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Prince Ali Rescue cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
