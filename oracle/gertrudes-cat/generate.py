"""Unmodified Gertrude's Cat content outside its quest class and dialogues (GCItemOnCat, LumberYardCratePlugin,
FluffNPC, LumberKittenNPC, SeasonedSardinePlugin and DoogleLeafInteraction) over a recording world.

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
RUN = ROOT / "runs/gertrudes-cat-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/handlers/item/withnpc/GCItemOnCat.kt",
    "content/region/misthalin/varrock/handlers/LumberYardCratePlugin.java",
    "content/region/misthalin/varrock/quest/gertrude/FluffNPC.java",
    "content/region/misthalin/varrock/quest/gertrude/LumberKittenNPC.java",
    "content/global/handlers/item/withitem/SeasonedSardinePlugin.java",
    "content/global/handlers/scenery/DoogleLeafInteraction.kt",
    "content/data/Quests.kt",
    "core/game/system/task/Pulse.java",
    "core/game/interaction/IntType.kt",
    "core/api/ContentInterface.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "content/global/handlers/item/withnpc/GertrudeCatUsePlugin.java",
    "core/api/ContentAPI.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/InteractionListeners.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/container/Container.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/impl/ForceMovement.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/player/link/quest/Quest.java",
    "core/game/node/entity/player/link/quest/QuestRepository.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/map/path/Pathfinder.java",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged GCItemOnCat (defineListeners and each use on Fluffs at every stage band, with and without the item, "
    "and the kittens' pulse run to its end), LumberYardCratePlugin (newInstance, squeeze-under from either side, "
    "search on a crate and on the kittens at every stage band, with and without the findkitten attribute, a free slot, "
    "the kittens held or banked, and each draw), FluffNPC (newInstance, construct, isHidden by stage and the "
    "hidefluff clock), LumberKittenNPC (newInstance, construct, init, tick through its mew and hide timers, isHidden "
    "by its field and stage, getIds), SeasonedSardinePlugin (newInstance, handle with and without each item) and "
    "DoogleLeafInteraction (defineListeners, the handler with and without room), with Quests, Pulse, IntType and "
    "ContentInterface, compiled with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact; "
    "RandomFunction's random(a, b) and random(max) are the original text over a recorded RANDOM.nextInt answered "
    "from the case's draws, and the two packages' System.currentTimeMillis is the case's clock. The Player "
    "(inventory and bank models, free slots, packet dispatch, attributes, quest repository, dialogue interpreter, "
    "location), NPC and AbstractNPC (id, location, NPC.create, init, clear, face, sendChat, setWalks, tick), the "
    "scenery and NPC definitions' handler maps, UseWithHandler, OptionHandler, InteractionListener's onUseWith and "
    "defineInteraction, Quest's getStage and monotonic setStage, the ContentAPI members the classes call "
    "(getQuestStage, setQuestStage, animate and sendMessage recorded; removeItem, addItem and sendChat over the "
    "recording inventory and entity), ForceMovement.run, Pathfinder.find and Path.walk, GameWorld (pulser, ticks) "
    "are recording adapters whose results come from declared case state; they are service inputs, not ports. "
    "GertrudeCatUsePlugin is read for provenance only: InteractionListeners.run answers every use it registers "
    "first. The driver registers the classes as the class scan does, invokes the registered option, use, listener "
    "and interaction handlers with the case's player and node, runs the pulser's pending pulses in rounds and acts "
    "on constructed NPCs. No option dispatch, movement, path finding, NPC rendering, dialogue interpreter, live world "
    "or quest framework behaviour is established by this corpus."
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
                      [ROOT / "runs/quests-oracle/json-simple-1.1.1.jar", ROOT / "runs/pyramid-plunder-oracle/json-simple-1.1.1.jar", ROOT / "runs/rogues-den-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/quests-oracle/ConstLib-1.4.28.jar", ROOT / "runs/pyramid-plunder-oracle/ConstLib-1.4.28.jar", ROOT / "runs/rogues-den-oracle/ConstLib-1.4.28.jar"])
    java, kotlin = [], []
    for name in UNMODIFIED:
        path = SERVER / name
        read(path)
        (java if name.endswith(".java") else kotlin).append(path)
    for name in OBSERVED:
        read(SERVER / name)
    random = read(SERVER / "core/tools/RandomFunction.java")
    spliced = {
        "ORIGINAL_RANDOM_RANGE": c.method(random, "public static final int random(int a, int b)"),
        "ORIGINAL_RANDOM_MAX": c.method(random, "public static final int random(int maxValue)"),
    }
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
    folder = ROOT / "fixtures/gertrudes-cat"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Gertrude's Cat fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Gertrude's Cat cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Gertrude's Cat cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
