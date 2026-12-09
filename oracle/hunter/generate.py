"""Unmodified hunter trap framework sources (Traps, the trap settings and nodes, TrapWrapper, TrapHook,
HunterManager, HunterGear, TrapCreatePulse, TrapDismantlePulse, HunterNPC) over a recording world.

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
RUN = ROOT / "runs/hunter-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

HUNTER = "content/global/skill/hunter/"
UNMODIFIED = [
    HUNTER + "Traps.java",
    HUNTER + "TrapSetting.java",
    HUNTER + "TrapNode.java",
    HUNTER + "BoxTrapNode.java",
    HUNTER + "NetTrapNode.kt",
    HUNTER + "MagicBoxSetting.java",
    HUNTER + "DeadfallSetting.java",
    HUNTER + "NetTrapSetting.java",
    HUNTER + "TrapWrapper.java",
    HUNTER + "TrapHook.java",
    HUNTER + "HunterManager.java",
    HUNTER + "HunterGear.java",
    HUNTER + "TrapCreatePulse.java",
    HUNTER + "TrapDismantlePulse.java",
    HUNTER + "HunterNPC.java",
    HUNTER + "HunterPlugin.java",
    HUNTER + "bnet/BNetTypes.java",
    HUNTER + "bnet/BNetNode.java",
    HUNTER + "bnet/ImplingNode.java",
    HUNTER + "bnet/BNetPulse.java",
    HUNTER + "pitfall/HunterPitfall.kt",
    HUNTER + "tracking/HunterTracking.kt",
    HUNTER + "tracking/TrailDefinition.kt",
    HUNTER + "tracking/CommonKebbitEast.kt",
    HUNTER + "tracking/PolarKebbitHunting.kt",
    HUNTER + "FalconryActivityPlugin.java",
    HUNTER + "falconry/FalconCatch.java",
    HUNTER + "falconry/FalconryCatchPulse.java",
    HUNTER + "falconry/FalconryZone.kt",
    HUNTER + "falconry/PiscFalconryListener.kt",
    HUNTER + "implings/ImplingData.kt",
    HUNTER + "implings/ImplingController.kt",
    HUNTER + "implings/ImplingBehavior.kt",
    HUNTER + "implings/ImplingSpawnerBehavior.kt",
    "content/global/skill/magic/spellconsts/Modern.kt",
    "core/api/TickListener.kt",
    "core/game/system/command/Privilege.kt",
    "core/tools/TickUtils.kt",
    "content/global/handlers/item/ImplingJarListener.kt",
    "core/api/Container.kt",
    "core/api/utils/WeightedItem.kt",
    "core/game/interaction/IntType.kt",
    "content/global/skill/firemaking/Log.java",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/game/system/task/Pulse.java",
    "core/game/world/map/Direction.java",
    "core/game/world/map/Point.java",
    "core/game/world/map/path/ClipMaskSupplier.java",
    "core/game/world/update/flag/context/Animation.java",
    "content/minigame/puropuro/PuroPuroPlugin.java",
    "content/minigame/puropuro/CropCircleController.kt",
    "content/minigame/puropuro/ImpDefenderBehavior.kt",
    HUNTER + "ImpBoxListener.kt",
    "content/data/Lamps.java",
    "content/data/LightSource.java",
    "core/api/IfaceSettingsBuilder.kt",
    "core/game/dialogue/FacialExpression.java",
    "core/game/node/entity/player/link/IronmanMode.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/api/Event.kt",
    "core/api/LoginListener.kt",
    "core/api/LogoutListener.kt",
    "core/game/event/EventHook.kt",
    "core/game/event/Events.kt",
    "core/cache/def/impl/AnimationDefinition.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/node/Node.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/node/entity/impl/WalkingQueue.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/item/Item.java",
    "core/game/node/item/GroundItem.java",
    "core/game/node/item/GroundItemManager.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/map/Location.kt",
    "core/game/world/map/RegionManager.kt",
    "core/game/world/update/flag/context/Graphics.java",
    "core/tools/RandomFunction.java",
    "core/tools/StringUtils.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "core/plugin/ClassScanner.kt",
    "core/cache/def/Definition.java",
    "core/cache/def/impl/NPCDefinition.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/game/node/item/ChanceItem.java",
    "core/game/node/entity/npc/drop/DropFrequency.java",
    "core/game/node/entity/combat/DeathTask.java",
    "core/game/container/impl/EquipmentContainer.java",
    "core/game/world/map/zone/ZoneMonitor.java",
    "core/game/activity/ActivityPlugin.java",
    "core/game/activity/ActivityManager.java",
    "core/game/world/map/zone/MapZone.java",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/api/MapArea.kt",
    "core/game/node/entity/impl/Projectile.java",
    "core/game/node/entity/player/link/HintIconManager.java",
    "core/game/world/repository/Repository.kt",
    "core/api/utils/WeightBasedTable.kt",
    "core/game/node/entity/impl/ForceMovement.java",
    "core/game/node/entity/combat/CombatStyle.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/game/node/entity/player/link/diary/AchievementDiaryManager.java",
    "core/game/interaction/InteractionListener.kt",
    "content/global/activity/ttrail/TreasureTrailManager.java",
    "core/game/node/entity/npc/NPCBehavior.kt",
    "core/api/Commands.kt",
    "core/api/utils/WeightedTable.kt",
    "core/game/world/map/build/ChunkFlags.java",
    "core/game/node/entity/player/link/SpellBookManager.java",
    "content/minigame/puropuro/ElnockInquisitorDialogue.java",
    "content/minigame/puropuro/FairyAerykaDialogue.java",
    "content/minigame/puropuro/WanderingImplingDialogue.java",
    "core/game/component/Component.java",
    "core/net/packet/PacketRepository.java",
    "core/net/packet/context/MinimapStateContext.java",
    "core/net/packet/out/MinimapState.java",
    "core/game/world/map/zone/ZoneBuilder.java",
    "core/game/world/map/zone/ZoneType.java",
    "core/game/node/entity/player/link/TeleportManager.java",
    "core/game/node/entity/impl/PulseManager.java",
]
# Identity hashes (HashMap and HashSet order over objects without their own
# hashCode) follow the JVM build and its run: hashCode=2 gives every object
# the identity hash 1, so such orders are the same on every JVM.
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = corpus.SCOPE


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


def between(text, start, end):
    a = text.index(start)
    b = text.index(end, a)
    return text[a:b].rstrip()


def splices():
    random = read(SERVER / "core/tools/RandomFunction.java")
    location = read(SERVER / "core/game/world/map/Location.kt")
    animator = read(SERVER / "core/game/node/entity/impl/Animator.java")
    table = read(SERVER / "core/api/utils/WeightBasedTable.kt")
    slots = re.findall(r"^\s+val (?:SLOT_CLUE_(?:EASY|MEDIUM|HARD)|CLUE_SCROLL_SLOTS) = .*$", table, re.M)
    if len(slots) != 4:
        raise RuntimeError("WeightBasedTable's clue slot constants differ from the four this adapter expects")
    weighted = read(SERVER / "core/api/utils/WeightedTable.kt")
    weighted = weighted[weighted.index("/**"):]
    if weighted.count("this.shuffled()") != 1:
        raise RuntimeError("WeightedTable.roll's shuffled() differs from the one call this adapter replaces")
    weighted = weighted.replace("this.shuffled()", "this.oracleShuffled()")
    flags = read(SERVER / "core/game/world/map/build/ChunkFlags.java")
    books = re.findall(r"^\s+((?:MODERN|ANCIENT|LUNAR)\(\d+\))", read(SERVER / "core/game/node/entity/player/link/SpellBookManager.java"), re.M)
    if len(books) != 3:
        raise RuntimeError("SpellBook differs from the three books this adapter expects")
    hash_start = location.index("    @JvmInline\n    value class LocationHash")
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* RANDOM_MAX */": c.method(random, "public static final int random(int maxValue)"),
        "/* ROLL */": c.method(random, "public static boolean roll(int chance)"),
        "/* RANDOM_ELEMENT */": c.method(random, "public static <T> T getRandomElement(T[] array)"),
        "/* RANDOMIZE */": c.method(random, "public static int randomize(int value)"),
        "/* LOCATION_CONSTRUCTORS */": between(location, "    @JvmOverloads\n    constructor(x: Int, y: Int, z: Int = 0)", "    constructor(location: Location)"),
        "/* LOCATION_PROPERTIES */": between(location, "    var x: Int", "    companion object {"),
        "/* LOCATION_CREATE */": line(location, "@JvmStatic @JvmOverloads fun create(x: Int, y: Int, z: Int = 0): Location"),
        "/* LOCATION_CREATE_COPY */": line(location, "@JvmStatic fun create(location: Location): Location = Location(location)"),
        "/* LOCATION_COPY_CONSTRUCTOR */": line(location, "constructor(location: Location) : this(location.hash)"),
        "/* LOCATION_SURROUNDING */": c.method(location, "val surroundingTiles: ArrayList<Location> get() {"),
        "/* LOCATION_DISTANCE */": c.method(location, "@JvmStatic fun getDistance(first: Location, second: Location): Double"),
        "/* LOCATION_DELTA */": line(location, "@JvmStatic fun getDelta(location: Location, other: Location): Location"),
        "/* LOCATION_INSTANCE_DISTANCE */": line(location, "fun getDistance(other: Location): Double = getDistance(this, other)"),
        "/* LOCATION_EQUALS */": c.method(location, "override fun equals(other: Any?): Boolean"),
        "/* LOCATION_TOSTRING */": line(location, "override fun toString(): String = \"[$x, $y, $z]\""),
        "/* LOCATION_HASHCODE */": line(location, "override fun hashCode(): Int = hash.hash"),
        "/* LOCATION_TRANSFORM */": line(location, "fun transform(diffX: Int, diffY: Int, z: Int): Location"),
        "/* LOCATION_TRANSFORM_DIRECTION */": line(location, "@JvmOverloads fun transform(dir: Direction, steps: Int = 1): Location"),
        "/* LOCATION_HASH */": c.method(location[hash_start:], "@JvmInline\n    value class LocationHash(val hash: Int) {"),
        "/* PRIORITY */": c.method(animator, "public static enum Priority"),
        "/* RANDOM_RANGE */": c.method(random, "public static final int random(int a, int b)"),
        "/* RANDOM_DOUBLE */": c.method(random, "public static final double random(double a, double b)"),
        "/* SKILL_SUCCESS */": c.method(random, "public static double getSkillSuccessChance(double low, double high, int level)"),
        "/* GET_CHANCE_ITEM */": c.method(random, "public static final ChanceItem getChanceItem(final ChanceItem[] items)"),
        "/* GET_RANDOM_ITEM */": c.method(read(SERVER / "core/game/node/item/ChanceItem.java"), "public Item getRandomItem()"),
        "/* DROP_RATES */": line(read(SERVER / "core/game/node/entity/npc/drop/DropFrequency.java"), "static int[] RATES"),
        "/* EQUIPMENT_SLOTS */": line(read(SERVER / "core/game/container/impl/EquipmentContainer.java"), "public static final int SLOT_HAT = 0"),
        "/* CLUE_SLOTS */": "\n".join(slots),
        "/* WEIGHTED_TABLE */": weighted,
        "/* TILE_OBJECT */": line(flags, "public static final int TILE_OBJECT"),
        "/* SOLID_TILE */": line(flags, "public static final int SOLID_TILE"),
        "/* SPELL_BOOKS */": ", ".join(books),
        "/* BANKABLE */": line(read(SERVER / "core/game/system/config/ItemConfigParser.kt"), 'const val BANKABLE = "bankable"'),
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
                      [ROOT / "runs/gathering-oracle/json-simple-1.1.1.jar", ROOT / "runs/doors-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/gathering-oracle/ConstLib-1.4.28.jar", ROOT / "runs/bank-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/hunter"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Hunter fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original hunter cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original hunter cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
