"""Unmodified summoning creation sources (pouches, scrolls, the obelisk options) and the beast of burden interface plugin over a recording world.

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
RUN = ROOT / "runs/summoning-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

SUMMONING = "content/global/skill/summoning/"
UNMODIFIED = [
    SUMMONING + "SummoningCreator.java",
    SUMMONING + "SummoningCreationPlugin.java",
    SUMMONING + "ObeliskOptionPlugin.java",
    SUMMONING + "SummoningPouch.java",
    SUMMONING + "SummoningScroll.java",
    SUMMONING + "familiar/BurdenInterfacePlugin.java",
    SUMMONING + "SummoningTrainingRoom.java",
    SUMMONING + "familiar/FamiliarFeedPlugin.java",
    SUMMONING + "familiar/FamiliarItemOptionPlugin.java",
    SUMMONING + "pet/Pets.java",
    SUMMONING + "pet/IncubatorEgg.java",
    SUMMONING + "pet/IncubatorHandler.kt",
    SUMMONING + "pet/IncubatorTimer.kt",
    "core/game/interaction/IntType.kt",
    "core/tools/Globals.kt",
    "core/tools/TickUtils.kt",
    "core/api/InputType.kt",
    "core/game/event/Event.kt",
    "core/game/system/task/Pulse.java",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    SUMMONING + "familiar/BurdenBeast.java",
    SUMMONING + "familiar/Familiar.java",
    SUMMONING + "familiar/FamiliarManager.java",
    SUMMONING + "pet/Pet.java",
    "core/tools/SystemLogger.kt",
    "core/api/ContentAPI.kt",
    "core/cache/def/impl/CS2Mapping.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/cache/misc/buffer/ByteBufferUtils.kt",
    "core/game/component/Component.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/event/Events.kt",
    "core/game/interaction/OptionHandler.java",
    "core/game/interaction/UseWithHandler.java",
    "core/game/container/Container.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/player/link/PacketDispatch.java",
    "core/game/world/map/RegionManager.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/world/update/flag/context/Graphics.java",
    "core/plugin/ClassScanner.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/system/timer/RSTimer.kt",
    "core/game/system/timer/PersistTimer.kt",
    "core/game/system/timer/TimerManager.kt",
    "core/game/world/map/Location.kt",
    "core/game/node/item/Item.java",
    "core/tools/StringUtils.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged SummoningCreator (with CreatePulse and SummoningNode), SummoningCreationPlugin (with ObeliskHandler), "
    "ObeliskOptionPlugin, SummoningPouch, SummoningScroll, BurdenInterfacePlugin, FamiliarFeedPlugin, FamiliarItemOptionPlugin, "
    "Pets, core.api.InputType, Event, Pulse, SkillPulse, NodeUsageEvent, Plugin "
    "and Initializable, compiled with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact. ContentAPI's Boolean "
    "sendInputDialogue, Animation's two short constructors and create, Graphics.create and the Skills constants are pinned text "
    "spliced verbatim. Player, Item, Scenery, Location, the inventory (a map of amounts: containsItem is true when at least the "
    "amount is held, also for an amount of zero or less; remove(Item...) takes each item of which the amount is held and answers "
    "whether every one was taken; add always succeeds), the static and dynamic Summoning levels with a recorded setLevel, lock, "
    "animate, visualize, dispatch, the interface manager's open and close, sendMessage (which, as the original, does nothing "
    "for null), sendRunScript, sendIfaceSettings, sendSceneryAnimation (which reads the object's location: a null object "
    "throws, as in the original), playAudio, the InputType sendInputDialogue (which records the type and the prompt and keeps "
    "the handler), Skills.addExperience, RegionManager.getObject (the case's declared object id at the tile, or null), "
    "CS2Mapping.forId (the case's declared map, a null mapping or a null map), ItemDefinition's examine, "
    "ItemDefinition.forId (null for the case's \"missingDefs\") and a recorded getHandlers().put, FamiliarManager's eat "
    "and summon(item, pet) (recorded; world/familiars' corpus covers them), a Pet adapter class, the Log constants, "
    "SceneryDefinition.setOptionHandler, ComponentDefinition.put, ClassScanner.definePlugin (records the class and runs its "
    "newInstance) and PulseManager.run (which records the pulse's fields as constructed, calls its start() as the original "
    "manager does and keeps it) are recording adapters whose results come from declared case state; they are service inputs, "
    "not ports. UseWithHandler and OptionHandler are adapters with the abstract handle (and the type constants, the allowed "
    "nodes and a recorded addHandler): their run, lookup, walk and destination members are not covered. The driver calls "
    "SummoningCreationPlugin.handle with the component, opcode, button and slot it names and item 0, ObeliskOptionPlugin.handle "
    "with an obelisk node and an option, ObeliskHandler.handle with an event of a used item on an obelisk, the last amount "
    "prompt's handler with an Integer or a String, and pulse() and stop() of the pulse the last run kept, not Pulse.update(): "
    "nothing here establishes on which ticks a pulse runs, that a finished pulse is stopped, how a pulse's exception is caught, "
    "or how PulseManager replaces a running pulse. No live world, original Container/Skills arithmetic, cache enum, interface "
    "dispatch, input prompt or item definition behaviour is established by this corpus. For BurdenInterfacePlugin the "
    "familiar manager (the case's declared familiar: none, a plain Familiar or a BurdenBeast), the beast's container and the "
    "inventory as a Container (declared slots read by capacity, get and the original getAmount) and BurdenBeast's transfer and "
    "withdrawAll (recorded, not run: world/familiars' own corpus covers them) are adapters; the driver calls handle with the "
    "component, opcode, button and slot it names and item 0. The tables operation also answers SummoningScroll.forPouch for "
    "every pouch id and a few others. The incubator: IncubatorHandler, IncubatorTimer and IncubatorEgg (unchanged, with "
    "IntType, core.tools' Globals and TickUtils, and StringUtils.isPlusN spliced verbatim) over adapters: the timer base "
    "classes (no manager: the player's one timer slot answers getTimer and hasTimerActive, and registerTimer records, then "
    "calls beforeRegister and onRegister as TimerManager.registerTimer does), InteractionListener's on and onUseWith "
    "(recorded, their handlers kept for the driver), the clock (an object named System in the incubator's package, which "
    "the unmodified IncubatorTimer resolves before java.lang.System: the case's \"now\", each read recorded), the player's "
    "location (the case's \"loc\"), the item names (the case's \"names\"), freeSlots (the case's \"free\"), addItem "
    "(recorded, the case's \"adds\"), removeItem (the original's body over the inventory adapter) and setVarbit (recorded; "
    "the varbit definition and varp arithmetic are not modelled). The driver calls the handlers with a scenery node, and the "
    "timer's parse, save, onRegister, run (for the player or an NPC) and the companion's getEggFor, registerEgg, removeEgg "
    "and varbitForRegion; IncubatorEgg.forItem for every egg and a few other ids. No timer scheduling (the initial delay, "
    "the run interval, removal after run answers false) is established here."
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
    api = read(SERVER / "core/api/ContentAPI.kt")
    animation = read(SERVER / "core/game/world/update/flag/context/Animation.java")
    graphics = read(SERVER / "core/game/world/update/flag/context/Graphics.java")
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* SEND_INPUT_BOOLEAN */": c.method(api, "fun sendInputDialogue(player: Player, numeric: Boolean, prompt: String, handler: (value: Any) -> Unit)"),
        "/* ANIMATION_ID */": c.method(animation, "public Animation(int id)"),
        "/* ANIMATION_CREATE */": c.method(animation, "public static Animation create(int id)"),
        "/* ANIMATION_PRIORITY */": c.method(animation, "public Animation(int id, Priority priority)"),
        "/* GRAPHICS_CREATE */": c.method(graphics, "public static Graphics create(int id)"),
        "/* IS_PLUS_N */": c.method(read(SERVER / "core/tools/StringUtils.java"), "public static boolean isPlusN(String word)"),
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
                      [ROOT / "runs/crafting-jewellery-oracle/json-simple-1.1.1.jar", ROOT / "runs/gathering-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/crafting-jewellery-oracle/ConstLib-1.4.28.jar", ROOT / "runs/gathering-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/summoning"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Summoning fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original summoning creation cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original summoning creation cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
