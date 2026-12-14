"""Unmodified Pyramid Plunder (PyramidPlunderMinigame, PlunderUtils, PlunderData, GuardianMummyDialogue, TarikDialogue) over a recording world.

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
RUN = ROOT / "runs/pyramid-plunder-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/minigame/pyramidplunder/PyramidPlunderMinigame.kt",
    "content/minigame/pyramidplunder/PlunderUtils.kt",
    "content/minigame/pyramidplunder/PlunderData.kt",
    "content/minigame/pyramidplunder/GuardianMummyDialogue.kt",
    "content/region/desert/sophanem/dialogue/TarikDialogue.kt",
    "core/game/system/task/Pulse.java",
    "core/game/interaction/IntType.kt",
    "core/game/dialogue/FacialExpression.java",
    "core/api/TickListener.kt",
    "core/api/LogoutListener.kt",
    "core/api/ContentInterface.kt",
    "core/tools/DialogueConst.kt",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "content/minigame/pyramidplunder/PyramidPlunderMummyNPC.java",
    "content/minigame/pyramidplunder/PyramidPlunderSwarmNPC.java",
    "core/api/ContentAPI.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/EmptyPlugin.kt",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/node/entity/impl/WalkingQueue.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/world/map/Direction.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged PyramidPlunderMinigame (defineListeners with every handler and its pulses, tick, logout, "
    "join), PlunderUtils, PlunderData (its initialiser included), GuardianMummyDialogue, TarikDialogue, Pulse, IntType, "
    "FacialExpression, TickListener, LogoutListener, ContentInterface and DialogueConst, compiled with Kotlin "
    "1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact. The Skills constants are pinned text spliced into an "
    "adapter shell. ContentAPI's functions (runTask's body is the original's), the Player (its identity hash code "
    "declared per case, as PlunderData's HashMaps are keyed by it), its skills, walking queue, pulse manager (run "
    "with the STANDARD type), interface manager, packet dispatch and dialogue interpreter, Location, Direction, "
    "Scenery and its definition's varbit, NPC, the mummy and swarm NPC classes (constructor, setRespawn, init, attack), "
    "DialogueFile, DialoguePlugin (npcl and playerl recorded unsplit; options is the original's sendOptions), InteractionListener's `on` and RandomFunction "
    "(RANDOM's nextInt and nextDouble answered from the case's declared draws) are recording adapters whose results "
    "come from declared case state; they are service inputs, not ports. Kotlin's Random.Default is the JDK's "
    "ThreadLocalRandom seeded per case (\"tlrSeed\"; the initialiser's from Oracle.INIT_SEED). System.currentTimeMillis "
    "against the next entrance switch is declared per case (due now or not for the case). The driver invokes the "
    "registered handlers with the case's player and node, the TickListener and LogoutListener members, join, the "
    "dialogue key open and the open file's or plugin's handle, and runs the pulser's pending pulses once per "
    "\"pulses\" op in submission order; no pulse runner, option dispatch, dialogue interpreter, live world, combat, "
    "NPC, teleport, varbit, overlay, poison or experience behaviour is established by this corpus."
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
                      [ROOT / "runs/rogues-den-oracle/json-simple-1.1.1.jar", ROOT / "runs/ranging-guild-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/rogues-den-oracle/ConstLib-1.4.28.jar", ROOT / "runs/ranging-guild-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/pyramid-plunder"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Pyramid Plunder fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Pyramid Plunder cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Pyramid Plunder cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
