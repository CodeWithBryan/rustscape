"""The Fishing Trawler classes over a recording world.

The class is compiled unchanged. Java/Kotlin are the test oracle only. --check never rewrites the
fixture.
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
RUN = ROOT / "runs/fishing-trawler-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/minigame/fishingtrawler/FishingTrawlerActivity.kt",
    "content/minigame/fishingtrawler/FishingTrawlerInteractionHandler.kt",
    "content/minigame/fishingtrawler/FishingTrawlerOverlay.kt",
    "content/minigame/fishingtrawler/FishingTrawlerSession.kt",
    "content/minigame/fishingtrawler/TrawlerLoot.kt",
    "content/global/skill/fishing/Fish.kt",
    "core/api/DialUtils.kt",
    "core/game/node/item/WeightedChanceItem.java",
    "core/game/system/command/sets/StatAttributeKeys.kt",
    "core/tools/Globals.kt",
    "core/tools/TickUtils.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "content/minigame/fishingtrawler/FishingTrawlerRewardInterface.kt",
    "core/api/ApiExtensions.kt",
    "core/api/ContentAPI.kt",
    "core/api/MapArea.kt",
    "core/game/activity/ActivityManager.java",
    "core/game/activity/ActivityPlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/interaction/InteractionListener.kt",
    "core/game/node/Node.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/item/Item.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/system/task/Pulse.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/map/Location.kt",
    "core/game/world/map/build/DynamicRegion.java",
    "core/game/world/map/zone/MapZone.java",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/plugin/ClassScanner.kt",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged FishingTrawlerActivity, FishingTrawlerSession, FishingTrawlerInteractionHandler (with NetLootDialogue "
    "and NetRepairDialogue), FishingTrawlerOverlay and TrawlerLoot, with Fish, DialUtils.splitLines, "
    "WeightedChanceItem, StatAttributeKeys, Globals and TickUtils, compiled with Kotlin 1.8.20/JDK 11 against "
    "ConstLib 1.4.28. The Player, NPC, Scenery/SceneryBuilder, DynamicRegion, MapZone/MapArea, ActivityPlugin/"
    "ActivityManager, DialoguePlugin/DialogueInterpreter, InteractionListener, GameWorld (ticks, pulser), "
    "ContentAPI members, RandomFunction (random(int) and random(double, double) as declared draws, roll and "
    "random(int, int) spliced from the original, rollWeightedChanceTable answering a declared row) and Kotlin's "
    "Random.Default (declared draws through a shadowed platform implementation) are recording adapters whose "
    "answers come from declared case state; they are service inputs, not ports. The driver resets the file-level "
    "state by reflection per case, runs the scan's construction and registration, the submitted pulses' pulse() "
    "as the pulser would, the listeners' handlers, the dialogues' open and handle, and the loot rolls. No pulse "
    "scheduling, dynamic region copy, NPC movement, scenery replacement, interface or bank in a world is "
    "established by this corpus; FishingTrawlerRewardInterface (never registered) is not driven."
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
                      [ROOT / "runs/slayer-entrances-oracle/json-simple-1.1.1.jar", ROOT / "runs/entrana-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/slayer-entrances-oracle/ConstLib-1.4.28.jar", ROOT / "runs/entrana-oracle/ConstLib-1.4.28.jar"])
    java, kotlin = [], []
    for name in UNMODIFIED:
        path = SERVER / name
        read(path)
        (java if name.endswith(".java") else kotlin).append(path)
    for name in OBSERVED:
        read(SERVER / name)
    random = read(SERVER / "core/tools/RandomFunction.java")
    spliced = {
        "/* ROLL */": c.method(random, "public static boolean roll(int chance)"),
        "/* RANDOM_RANGE */": c.method(random, "public static final int random(int a, int b)"),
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
    # The shadowed kotlin.internal class is javac's only: kotlinc refuses sources in the kotlin package.
    visible = [p for p in java if not str(p).startswith(str(staged / "kotlin"))]
    run(["java", "-Xmx1g", "-cp", os.pathsep.join(map(str, jars)), "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
         "-no-stdlib", "-no-reflect", "-nowarn", "-jvm-target", "11", "-classpath", compile_cp, "-d", classes,
         *kotlin, *visible])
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
    folder = ROOT / "fixtures/fishing-trawler"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Fishing trawler fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original fishing trawler cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original fishing trawler cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
