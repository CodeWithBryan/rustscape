"""The Blast Furnace (content/minigame/blastfurnace) over a recording world.

The classes are compiled unchanged (KeldagrimPlugin's BlastFurnaceDoorDialogue spliced from its file unchanged).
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
RUN = ROOT / "runs/blast-furnace-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

BF = "content/minigame/blastfurnace/"
UNMODIFIED = [
    BF + "BlastFurnace.kt",
    BF + "BlastConsts.kt",
    BF + "BlastState.kt",
    BF + "BFOreContainer.kt",
    BF + "BFPlayerState.kt",
    BF + "BFBeltOre.kt",
    BF + "BFSceneryController.kt",
    BF + "BFTempEntranceTimer.kt",
    BF + "BlastFurnaceListeners.kt",
    BF + "BlastFurnaceInterfaceListener.kt",
    "content/global/skill/smithing/smelting/Bar.java",
    "content/region/misc/keldagrim/dialogue/BlastFurnaceForemanNPC.kt",
    "core/tools/DialogueConst.kt",
    "core/plugin/Initializable.java",
]
KELDAGRIM = "content/region/misc/keldagrim/handlers/KeldagrimPlugin.kt"
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    KELDAGRIM,
    "core/api/ContentAPI.kt",
    "core/api/MapArea.kt",
    "core/api/PersistPlayer.kt",
    "core/api/TickListener.kt",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/dialogue/DialogueTopic.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/InterfaceListener.kt",
    "core/game/system/timer/RSTimer.kt",
    "core/game/system/timer/PersistTimer.kt",
    "core/game/world/map/Location.kt",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged BlastFurnace (the MapArea's enter and leave, PersistPlayer's save and parse, the TickListener's tick and "
    "the companion: placeAllOre, the player states, addOreToBelt, the belt counts, getNeededCoal, getBarForOreId, "
    "getNpcForOre, getEntranceFee, enter, insideBorders), BlastConsts, BlastState, BFOreContainer, BFPlayerState, "
    "BFBeltOre, BFSceneryController, BFTempEntranceTimer, BlastFurnaceListeners, BlastFurnaceInterfaceListener, Bar and "
    "KeldagrimPlugin's BlastFurnaceDoorDialogue (spliced unchanged) and BlastFurnaceForemanNPC (the prototype's getIds, "
    "construct, handleTickActions), compiled with JDK 11 over recording adapters; each "
    "case runs in a class loader of its own (fresh companion statics). ContentAPI, the players (declared levels, "
    "varbits, a 28-slot inventory with declared stackables, equipment, run energy, lifepoints, the timer's presence), "
    "the declared scenery (replaced and removed in place), NPC.create/init/clear, RandomFunction (declared draws), the "
    "listeners' and interfaces' registration, DialogueFile's end/options/showTopics, the pulses (run by the driver), "
    "forceMove (its callback run by the driver), queueScript (recorded, not run), AbstractNPC (its base "
    "handleTickActions recorded, not run) and sendChat (a message of the foreman's MESSAGES recorded as its membership: "
    "MESSAGES.random() draws from Kotlin's unseeded Random.Default) are recording adapters; they are "
    "service inputs, not ports. Not established: the area's zone, the pulses' scheduling, the forced movement, the "
    "dialogue framework's topic jumps, the interfaces' contents, which foreman message is chosen, and "
    "BlastFurnaceForemanDialogue (a content-kit corpus of its own)."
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
    text = read(SERVER / KELDAGRIM)
    start = text.index("class BlastFurnaceDoorDialogue")
    depth, i = 0, text.index("{", start)
    while True:
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                break
        i += 1
    return {"/* DOOR_DIALOGUE */": text[start:i + 1]}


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
                      [ROOT / "runs/mta-oracle/json-simple-1.1.1.jar", ROOT / "runs/entrana-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/mta-oracle/ConstLib-1.4.28.jar", ROOT / "runs/entrana-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/blast-furnace"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Blast Furnace fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Blast Furnace cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Blast Furnace cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
