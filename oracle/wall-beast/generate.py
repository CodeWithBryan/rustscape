"""WallBeastBehavior and WallBeastNTrigger over a recording world.

WallBeastBehavior.kt and ContentInterface.kt are compiled unchanged. Java/Kotlin are the
test oracle only. --check never rewrites the fixture.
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
RUN = ROOT / "runs/wall-beast-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/misthalin/lumbridge/handlers/WallBeastBehavior.kt",
    "core/api/ContentInterface.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/api/MapArea.kt",
    "core/game/interaction/MovementPulse.java",
    "core/game/interaction/Script.kt",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/combat/ImpactHandler.java",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/NPCBehavior.kt",
    "core/game/node/entity/player/Player.java",
    "core/game/system/task/Pulse.java",
    "core/game/world/map/Location.kt",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/game/world/repository/Repository.kt",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged WallBeastBehavior.kt (WallBeastBehavior and WallBeastNTrigger with its companion) and "
    "ContentInterface.kt, compiled with Kotlin 1.8.20/JDK 11 against ConstLib 1.4.28. ContentAPI's lock, stopWalk, "
    "face, queueScript, animate, delayScript, stopExecuting, transformNpc, impact and inEquipment, the MapArea "
    "interface, NPCBehavior's constructor and hooks, NPC's walkRadius, isNeverWalks, id and reTransform, the "
    "entity's location and pulse manager's current pulse (a MovementPulse whose stop is recorded, another pulse or "
    "none), Repository.npcs (the declared NPCs in order), ZoneBorders' constructor, ImpactHandler.HitsplatType and "
    "QueueStrength are recording adapters answering from declared case state; Location.getDistance is the original "
    "body; Kotlin's Random.Default (the (13..18).random() hit) is a shadowed JDK8PlatformImplementations answering "
    "the case's declared draws. They are service inputs, not ports. The driver calls onCreation, onDeathFinished, "
    "defineAreaBorders, areaEnter, findNearestNPC and isHelmetInEquipment, and runs each queued lambda at the stages "
    "a case names, as the script processor would. No zone entry, script queue timing, NPC transform or combat hit "
    "in a world is established by this corpus."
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
                      sorted(ROOT.glob("runs/*-oracle/json-simple-1.1.1.jar")))
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      sorted(ROOT.glob("runs/*-oracle/ConstLib-1.4.28.jar")))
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
    folder = ROOT / "fixtures/wall-beast"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Wall beast fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original wall beast cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original wall beast cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
