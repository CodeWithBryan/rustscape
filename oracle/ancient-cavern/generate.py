"""The Ancient Cavern (content/global/skill/slayer/dungeon/AncientCavern.java, WhirlpoolWarningDialogue.kt) over a recording world.

The classes are compiled unchanged with BarbarianTraining, DialogueConst, Pulse, Animation and CloseEvent; pinned text is spliced into adapters.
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
RUN = ROOT / "runs/ancient-cavern-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/skill/slayer/dungeon/AncientCavern.java",
    "content/global/skill/slayer/dungeon/WhirlpoolWarningDialogue.kt",
    "content/region/kandarin/quest/barbariantraining/BarbarianTraining.kt",
    "core/tools/DialogueConst.kt",
    "core/game/system/task/Pulse.java",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/component/CloseEvent.java",
]
RANDOM = "core/tools/RandomFunction.java"
ANIMATOR = "core/game/node/entity/impl/Animator.java"
LOCATION = "core/game/world/map/Location.kt"
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    RANDOM, ANIMATOR, LOCATION,
    "core/api/ContentAPI.kt",
    "core/game/interaction/OptionHandler.java",
    "core/game/interaction/MovementPulse.java",
    "core/game/world/map/zone/MapZone.java",
    "core/game/world/map/zone/ZoneBuilder.java",
    "core/game/node/entity/combat/ImpactHandler.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/component/Component.java",
    "core/plugin/ClassScanner.kt",
    "content/global/skill/agility/AgilityHandler.java",
    "core/net/packet/context/MinimapStateContext.java",
    "core/game/node/entity/player/link/InterfaceManager.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged AncientCavern (newInstance with the zone's configure and the whirlpool's OptionHandler on 25274, its "
    "handle with the familiar refusal, the warning and the dive's Pulse(1, player) run tick by tick, its getDestination "
    "as MovementPulse calls it (mover, destination), interact's log ride 25216 with its Pulse(1) and overlay CloseEvent, "
    "the skeleton piles 25362 with removeSkeleton's Pulse(200)) and WhirlpoolWarningDialogue, with BarbarianTraining, "
    "DialogueConst, Pulse, Animation and CloseEvent, compiled with Kotlin 1.8.20/JDK 11 against ConstLib 1.4.28; each "
    "case runs in a class loader of its own. RandomFunction.random(int) and random(int, int), Animator.Priority and "
    "Location.create and transform(Int, Int, Int) are pinned text spliced into adapter shells; RandomFunction.RANDOM is "
    "the JDK's java.util.Random seeded per case. ContentAPI, the player's skills, familiar manager, inventory, interface "
    "manager, packet dispatch, impact handler, locks and attributes, NPC.create and the NPC's members, SceneryBuilder, "
    "AgilityHandler.forceWalk, the pulser, MapZone, ZoneBuilder, ClassScanner and the scenery definition's handlers "
    "are recording adapters answered from declared case state; they are service inputs, not ports. Not established: "
    "the zone's borders and restrictions in a world, the monitor that asks interact, the force walk, the interfaces' "
    "contents, the NPC's combat and the pulser's scheduling."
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


def line(text, prefix):
    for candidate in text.split("\n"):
        if candidate.strip().startswith(prefix):
            return candidate.strip()
    raise RuntimeError(f"no line starts with {prefix}")


def splices():
    random = read(SERVER / RANDOM)
    one = c.method(random, "public static final int random(int maxValue)")
    # The draw is recorded first; the body is the original's.
    one = one.replace("{", "{ oracle.W.emit(\"random\", maxValue);", 1)
    location = read(SERVER / LOCATION)
    return {
        "/* RANDOM_INT */": one,
        "/* RANDOM_RANGE */": c.method(random, "public static final int random(int a, int b)"),
        "/* PRIORITY */": c.method(read(SERVER / ANIMATOR), "public static enum Priority"),
        "/* LOCATION_CREATE */": line(location, "@JvmStatic @JvmOverloads fun create(x: Int, y: Int, z: Int = 0)"),
        "/* LOCATION_TRANSFORM */": line(location, "fun transform(diffX: Int, diffY: Int, z: Int): Location"),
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
                      [ROOT / "runs/canoe-oracle/json-simple-1.1.1.jar", ROOT / "runs/mta-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/canoe-oracle/ConstLib-1.4.28.jar", ROOT / "runs/mta-oracle/ConstLib-1.4.28.jar"])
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
    if kotlin:
        run(["java", "-Xmx1g", "-cp", os.pathsep.join(map(str, jars)), "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
             "-no-stdlib", "-no-reflect", "-nowarn", "-jvm-target", "11", "-classpath", compile_cp, "-d", classes,
             *kotlin, *java])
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
    folder = ROOT / "fixtures/ancient-cavern"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("ancient-cavern fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Ancient Cavern cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Ancient Cavern cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
