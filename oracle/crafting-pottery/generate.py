"""Unmodified crafting sources (pottery) over a recording world.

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
RUN = ROOT / "runs/crafting-pottery-oracle"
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
    CRAFTING + "PotteryPlugin.java",
    CRAFTING + "pottery/PotteryItem.java",
    CRAFTING + "pottery/PotteryPulse.java",
    CRAFTING + "pottery/FirePotteryPulse.java",
    "core/game/system/task/Pulse.java",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/cache/def/impl/ItemDefinition.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/dialogue/SkillDialogueHandler.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/node/Node.java",
    "core/game/node/item/Item.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/node/entity/player/link/PacketDispatch.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/game/node/entity/player/link/diary/AchievementDiaryManager.java",
    "core/game/world/map/Location.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/container/Container.java",
    "core/tools/StringUtils.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged PotteryPlugin (with FireOvenPlugin and FireUseHandler), PotteryItem, PotteryPulse, "
    "FirePotteryPulse, Pulse, SkillPulse, NodeUsageEvent, Plugin and Initializable, compiled with Kotlin 1.8.20/JDK 11 "
    "against the pinned ConstLib 1.4.28 artifact. StringUtils.isPlusN, SkillDialogue's constants and forLength, and "
    "Animation's two short constructors and create are pinned text spliced verbatim. Player, Item, the inventory (a map "
    "of amounts: contains is true when at least the amount is held; remove takes the amount when it is held; add always "
    "succeeds), the level, sendMessage, Skills.addExperience, the attribute store (a map the case resets, seeded with "
    "the case's spun-bowl flag), Location.withinDistance (which records the other location and answers the case's "
    "declared flag, not a distance), the diary manager's finishTask, SkillDialogueHandler (its constructor, an open "
    "that records the handler's class, type and items and keeps it, and the two overridable methods: display, buttons "
    "and amounts are not here) and PulseManager.run (which records the pulse's class and fields as constructed, calls "
    "its start() as the original manager does and keeps it) are recording adapters whose results come from declared "
    "case state; they are service inputs, not ports. Item.getName, which the original fixes from the definition when "
    "the Item is constructed (for a PotteryItem, when the enum is initialised), is a declared name (the corpus's table "
    "in oracle/crafting-pottery/cases.py, or a case's own name or null) read when asked and not recorded: no name is "
    "read from the cache. UseWithHandler is an adapter with the type constants, the allowed nodes and a recorded "
    "addHandler: its run, its lookup by key and its pulses are not covered. OptionHandler is an adapter with the "
    "abstract handle and a null getDestination; SceneryDefinition records what is put in a definition's handlers. The "
    "Skills constants and the DiaryType constants' names are pinned text spliced into adapter shells. The driver calls "
    "PotteryPlugin.handle and FireUseHandler.handle with an event of a used item it names (or none) and no node used "
    "with, FireOvenPlugin.handle with a null node, create(amount, index) and getAll(index) of the handler the last "
    "open kept, and pulse() and stop() of the pulse the last run kept, not Pulse.update(): nothing here establishes "
    "on which ticks a pulse runs, that a finished pulse is stopped, how PulseManager replaces a running pulse, which "
    "amounts and indexes SkillDialogueHandler passes, or how an option or a use-with reaches these handlers. No live "
    "world, original Container/Skills arithmetic, location, dialogue, diary, attribute persistence or item definition "
    "behaviour is established by this corpus."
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
    dialogue = read(SERVER / "core/game/dialogue/SkillDialogueHandler.kt")
    constants = re.findall(r"^\s+([A-Z_]+\(\d+, \d+, \d+\)) \{$", dialogue, re.M)
    if len(constants) != 6:
        raise RuntimeError("SkillDialogue constants differ from the six this adapter expects")
    diaries = re.findall(r"^    ([A-Z_]+)\(\"", read(SERVER / "core/game/node/entity/player/link/diary/DiaryType.java"), re.M)
    if len(diaries) != 6 or diaries[1] != "VARROCK" or diaries[2] != "LUMBRIDGE":
        raise RuntimeError("DiaryType differs from the six constants this adapter expects")
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* IS_PLUS_N */": c.method(read(SERVER / "core/tools/StringUtils.java"), "public static boolean isPlusN(String word)"),
        "/* SKILL_DIALOGUE_CONSTANTS */": ", ".join(constants),
        "/* FOR_LENGTH */": c.method(dialogue, "fun forLength(length2: Int): SkillDialogue?"),
        "/* DIARY_TYPES */": ", ".join(diaries),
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
    folder = ROOT / "fixtures/crafting-pottery"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Crafting pottery fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original pottery cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original pottery cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
