"""Unmodified crafting sources (light sources and snelms) over a recording world.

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
RUN = ROOT / "runs/crafting-lights-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

CRAFTING = "content/global/skill/crafting/"
UNMODIFIED = [
    CRAFTING + "lightsources/LanternCrafting.kt",
    CRAFTING + "lightsources/LightSourceLighter.kt",
    CRAFTING + "lightsources/LightSourceExtinguisher.kt",
    CRAFTING + "lightsources/LightSources.kt",
    CRAFTING + "SnelmCraftPlugin.java",
    "core/game/system/task/Pulse.java",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "content/data/LightSource.java",
    "core/api/ContentAPI.kt",
    "core/cache/def/impl/ItemDefinition.java",
    "core/game/container/Container.java",
    "core/game/event/Events.kt",
    "core/game/interaction/OptionHandler.java",
    "core/game/interaction/UseWithHandler.java",
    "core/game/node/Node.java",
    "core/game/node/item/Item.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/node/entity/player/Player.java",
    "core/game/world/map/Location.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/tools/SystemLogger.kt",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged LanternCrafting, LightSourceLighter, LightSourceExtinguisher, LightSources, SnelmCraftPlugin "
    "(with SnelmCraftPulse), Pulse, SkillPulse, NodeUsageEvent, Plugin and Initializable, compiled with Kotlin "
    "1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact. Animation's two short constructors and create are pinned "
    "text spliced verbatim; Log's constants and LitLightSourceEvent are retyped as pinned. Player, Item, the inventory "
    "(a Container adapter over a map of amounts: remove takes the amount when it is held; add always succeeds; replace "
    "records the slot and throws outside the 28), the levels (declared per skill, dynamic and static), sendMessage, "
    "ContentAPI sendMessage, teleport, closeDialogue and log, Player.dispatch and lock, Skills.addExperience, "
    "ItemDefinition.setOptionHandler, LightSource.getActiveLightSource (which answers the case's declared active product "
    "or null, not the original's inventory and equipment search), the player's location (declared coordinates, with "
    "isInRegion answering the case's declared region and withinDistance a declared flag, not the original's arithmetic) "
    "and PulseManager.run (which records the pulse as constructed, calls its start() as the original manager does and "
    "keeps it) are recording adapters whose results come from declared case state; they are service inputs, not ports. "
    "Item.getName is a declared name (the corpus's table in oracle/crafting-lights/cases.py, or a case's own name or "
    "null) read when asked and not recorded. UseWithHandler is an adapter with the type constants, the allowed nodes and "
    "a recorded addHandler: its run, its lookup by key and its pulses are not covered; OptionHandler is an adapter with "
    "the abstract handle. The Skills constants are pinned text spliced into an adapter shell. The driver calls each "
    "plugin's handle with an event of the items it names (or a null event), the extinguisher's handle with an item (or "
    "null), and pulse() and stop() of the pulse the last run kept, not Pulse.update(): nothing here establishes on which "
    "ticks a pulse runs, that a finished pulse is stopped, how PulseManager replaces a running pulse, how a use-with or "
    "an item option reaches these handlers, or what a lock does. No live world, original Container/Skills arithmetic, "
    "region, teleport, event, light source table or item definition behaviour is established by this corpus."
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
    animation = read(SERVER / "core/game/world/update/flag/context/Animation.java")
    logs = re.search(r"enum class Log \{([^}]*)\}", read(SERVER / "core/tools/SystemLogger.kt")).group(1).split()
    if logs != ["FINE,", "INFO,", "WARN,", "ERR,", "DEBUG"]:
        raise RuntimeError("Log differs from the five constants this adapter retypes")
    if "data class LitLightSourceEvent(val litLightSourceId: Int) : Event" not in read(SERVER / "core/game/event/Events.kt"):
        raise RuntimeError("LitLightSourceEvent differs from the adapter's")
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* NAMES */": corpus.names(),
        "/* ANIMATION_ID */": c.method(animation, "public Animation(int id)"),
        "/* ANIMATION_CREATE */": c.method(animation, "public static Animation create(int id)"),
        "/* ANIMATION_PRIORITY */": c.method(animation, "public Animation(int id, Priority priority)"),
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
                      [ROOT / "runs/herblore-oracle/json-simple-1.1.1.jar", ROOT / "runs/gathering-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/herblore-oracle/ConstLib-1.4.28.jar", ROOT / "runs/gathering-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/crafting-lights"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Crafting lights fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original light source crafting cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original light source crafting cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
