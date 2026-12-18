"""The canoes along the River Lum (content/global/travel/canoe/CanoeListener.kt) over a recording world.

The listener is compiled unchanged with Pulse, Animation, IntType and Script.kt; pinned text is spliced into adapters.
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
RUN = ROOT / "runs/canoe-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/travel/canoe/CanoeListener.kt",
    "core/game/system/task/Pulse.java",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/interaction/IntType.kt",
    "core/game/interaction/Script.kt",
]
TOOL = "content/data/skill/SkillingTool.java"
RANDOM = "core/tools/RandomFunction.java"
SKILLS = "core/game/node/entity/skill/Skills.java"
ANIMATOR = "core/game/node/entity/impl/Animator.java"
LOCATION = "core/game/world/map/Location.kt"
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    TOOL, RANDOM, SKILLS, ANIMATOR, LOCATION,
    "core/api/ContentAPI.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/InterfaceListener.kt",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/cache/def/impl/AnimationDefinition.java",
    "core/net/packet/PacketRepository.java",
    "core/net/packet/context/MinimapStateContext.java",
    "core/game/node/entity/player/link/TeleportManager.java",
    "core/game/node/entity/player/link/InterfaceManager.java",
    "content/global/skill/summoning/familiar/FamiliarManager.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged CanoeListener (its destination overrides, the station sceneries' chop-down, shape-canoe, float and paddle "
    "options with their queued scripts run stage by stage, the shaping interface 52's onOpen and buttons with the shaping "
    "Pulse(3) and its success roll, the station map 53's onOpen and buttons with the ride's Pulse() run tick by tick), "
    "with Pulse, Animation, IntType and Script.kt (QueueStrength), compiled with Kotlin 1.8.20/JDK 11 against ConstLib "
    "1.4.28; each case runs in a class loader of its own. SkillingTool's constants, RandomFunction.randomDouble and "
    "getSkillSuccessChance, Skills' constants, Animator.Priority, Location.regionId and transform(Location) are pinned "
    "text spliced into adapter shells; ThreadLocalRandom is the JDK's own, its seed set per case. ContentAPI, "
    "SkillingTool.getHatchet (the case's tool), the scenery definition's configFile, the animation durations, the "
    "familiar manager, the interface manager's tabs, the minimap packet and SceneryBuilder.add are recording adapters "
    "answered from declared case state; they are service inputs, not ports. Not established: the script queue's and "
    "pulse manager's scheduling, the interfaces' and overlays' contents, the varbits' effect on the scenery, the "
    "teleport and the sinking canoe in a world."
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
    tool = read(SERVER / TOOL)
    start = tool.index("BRONZE_AXE(")
    end = tool.index(";", tool.index("BUTTERFLY_NET_CLASS5(")) + 1
    random = c.method(read(SERVER / RANDOM), "public static final double randomDouble(double maxValue)")
    # The draw is recorded first; the body is the original's.
    random = random.replace("{", "{ oracle.W.emit(\"random_double\", maxValue);", 1)
    location = read(SERVER / LOCATION)
    return {
        "/* TOOL_CONSTANTS */": tool[start:end],
        "/* RANDOM_DOUBLE */": random,
        "/* SKILL_SUCCESS_CHANCE */": c.method(read(SERVER / RANDOM), "public static double getSkillSuccessChance(double low, double high, int level)"),
        "/* WOODCUTTING */": line(read(SERVER / SKILLS), "public static final int ATTACK = 0"),
        "/* PRIORITY */": c.method(read(SERVER / ANIMATOR), "public static enum Priority"),
        "/* LOCATION_REGION_ID */": line(location, "val regionId: Int get()"),
        "/* LOCATION_TRANSFORM_LOCATION */": line(location, "fun transform(l: Location): Location"),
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
    folder = ROOT / "fixtures/canoe"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("canoe fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original canoe cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original canoe cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
