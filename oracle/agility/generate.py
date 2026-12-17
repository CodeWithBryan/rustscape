"""Unmodified agility sources (AgilityHandler, AgilityCourse, the Gnome Stronghold, Barbarian Outpost and Wilderness courses, AgilityShortcut and its shortcuts, StileShortcut and the grapples) over a recording world.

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
RUN = ROOT / "runs/agility-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

AGILITY = "content/global/skill/agility/"
UNMODIFIED = [
    AGILITY + "AgilityHandler.java",
    AGILITY + "AgilityCourse.java",
    AGILITY + "GnomeStrongholdCourse.kt",
    AGILITY + "BarbarianOutpostCourse.kt",
    AGILITY + "WildernessCourse.kt",
    AGILITY + "AgilityShortcut.java",
    AGILITY + "shortcuts/CrumblingWallShortcut.java",
    AGILITY + "shortcuts/LogBalanceShortcut.java",
    AGILITY + "shortcuts/FenceJumpShortcut.java",
    AGILITY + "shortcuts/AlKharidPitShortcut.java",
    AGILITY + "shortcuts/ZanarisSqueezeShortcut.java",
    AGILITY + "shortcuts/StrangeFloorShortcut.java",
    AGILITY + "shortcuts/PipeShortcut.kt",
    AGILITY + "shortcuts/MonkeyBarShortcut.java",
    "core/game/node/entity/impl/ForceMovement.java",
    "core/game/system/task/Pulse.java",
    "core/game/world/map/Direction.java",
    "core/game/world/map/Point.java",
    "core/game/world/map/path/ClipMaskSupplier.java",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/world/update/flag/context/ForceMoveCtx.kt",
    "core/game/world/update/flag/EntityFlag.kt",
    "core/game/node/entity/impl/PulseType.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "core/game/interaction/Script.kt",
    AGILITY + "shortcuts/TunnelShortcut.java",
    AGILITY + "shortcuts/RockClimbShortcut.kt",
    AGILITY + "shortcuts/BarSqueezeShortcut.java",
    AGILITY + "shortcuts/BasaltRockShortcut.kt",
    AGILITY + "shortcuts/SteppingStoneShortcut.kt",
    AGILITY + "shortcuts/RopeSwing.java",
    "content/data/Quests.kt",
    "core/game/world/map/MapDistance.java",
    "core/game/interaction/IntType.kt",
    "core/api/utils/Vector.kt",
    AGILITY + "shortcuts/StileShortcut.kt",
    AGILITY + "shortcuts/grapple/AbstractGrappleShortcut.kt",
    AGILITY + "shortcuts/grapple/AbstractOneWayGrapple.kt",
    AGILITY + "shortcuts/grapple/AbstractTwoWayGrapple.kt",
    AGILITY + "shortcuts/grapple/AlKharidGrapple.kt",
    AGILITY + "shortcuts/grapple/CatherbyGrappleShortcut.kt",
    AGILITY + "shortcuts/grapple/FaladorGrapple.kt",
    AGILITY + "shortcuts/grapple/KaramjaGrapple.kt",
    AGILITY + "shortcuts/grapple/WallGrappleInterface.kt",
    AGILITY + "shortcuts/grapple/WaterOrbGrapple.kt",
    AGILITY + "shortcuts/grapple/YanilleGrapple.kt",
    AGILITY + "pyramid/AgilityPyramidCourse.java",
    AGILITY + "pyramid/AgilityPyramidZone.java",
    AGILITY + "pyramid/MovingBlockNPC.java",
    AGILITY + "pyramid/RollingBlock.java",
    "core/game/system/task/MovementHook.java",
    AGILITY + "brimhaven/BrimhavenCourse.java",
    AGILITY + "brimhaven/BrimhavenArena.java",
    AGILITY + "brimhaven/FloorSpikes.java",
    AGILITY + "brimhaven/SpinningBlades.java",
    AGILITY + "brimhaven/BladeTrap.java",
    AGILITY + "brimhaven/DartTrap.java",
    AGILITY + "brimhaven/PressurePad.java",
    "content/global/handlers/iface/AgilityTicketInterface.java",
    "core/game/dialogue/FacialExpression.java",
    "content/region/morytania/werewolfagility/AgilityCourse.kt",
    "content/region/morytania/werewolfagility/SkullballCourse.kt",
    "content/region/karamja/brimhaven/handlers/BrimhavenDungeonListeners.kt",
    "content/region/karamja/brimhaven/handlers/BrimhavenUtils.kt",
    "content/region/kandarin/yanille/handlers/YanilleAgilityDungeon.kt",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/interaction/MovementPulse.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/node/Node.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/combat/ImpactHandler.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/impl/WalkingQueue.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/player/link/TeleportManager.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/map/Location.kt",
    "content/region/kandarin/barcrawl/BarcrawlManager.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/cache/def/impl/NPCDefinition.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/global/action/ClimbActionHandler.java",
    "core/game/node/entity/player/link/PacketDispatch.java",
    "core/game/world/update/flag/context/Graphics.java",
    "core/plugin/ClassScanner.kt",
    "core/game/node/entity/player/link/diary/AchievementDiaryManager.java",
    "core/game/node/entity/player/link/diary/AchievementDiary.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/tools/RandomFunction.java",
    "core/game/interaction/InteractionListener.kt",
    "core/game/component/Component.java",
    "core/game/activity/ActivityManager.java",
    "core/game/activity/ActivityPlugin.java",
    "core/game/node/entity/player/link/InterfaceManager.java",
    "core/net/packet/PacketRepository.java",
    "core/net/packet/context/MinimapStateContext.java",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/game/world/map/zone/ZoneBuilder.java",
    "core/game/world/map/zone/MapZone.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/cache/def/impl/VarbitDefinition.java",
    "core/tools/StringUtils.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/node/entity/player/link/HintIconManager.java",
    "core/game/node/item/GroundItemManager.java",
    "core/game/node/entity/impl/Projectile.java",
    "core/net/packet/context/CameraContext.java",
    "core/game/world/map/Region.java",
    "core/api/MapArea.kt",
    "core/game/node/entity/npc/NPCBehavior.kt",
    "core/game/world/map/RegionManager.kt",
    "core/cache/def/impl/AnimationDefinition.java",
    "content/data/skill/SkillingTool.java",
    "core/game/node/entity/impl/PulseManager.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged AgilityHandler, AgilityCourse, GnomeStrongholdCourse, BarbarianOutpostCourse (its "
    "BarbarianGuardDialogue compiled, registered and never run), WildernessCourse, AgilityShortcut, CrumblingWallShortcut, "
    "LogBalanceShortcut, FenceJumpShortcut, AlKharidPitShortcut, ZanarisSqueezeShortcut, StrangeFloorShortcut, "
    "PipeShortcut, MonkeyBarShortcut, TunnelShortcut, RockClimbShortcut, BarSqueezeShortcut, BasaltRockShortcut, "
    "SteppingStoneShortcut, RopeSwing, StileShortcut, AbstractGrappleShortcut, AbstractOneWayGrapple, AbstractTwoWayGrapple, "
    "AlKharidGrapple, CatherbyGrappleShortcut, FaladorGrapple (AbstractFaladorGrapple, FaladorGrappleNorth and -South), "
    "KaramjaGrapple, WallGrappleInterface (WallGrappleInterfaceImpl), WaterOrbGrapple, YanilleGrapple, AgilityPyramidCourse, "
    "AgilityPyramidZone, MovingBlockNPC, RollingBlock, MovementHook, BrimhavenCourse, BrimhavenArena, FloorSpikes, "
    "SpinningBlades, BladeTrap, DartTrap, PressurePad, AgilityTicketInterface, the Werewolf course's AgilityCourse and "
    "SkullballCourse (werewolfagility; with SkullballBehavior, FacialExpression and the MapArea and NPCBehavior shells), "
    "BrimhavenDungeonListeners and BrimhavenUtils (the Brimhaven Dungeon), YanilleAgilityDungeonListeners with its "
    "YanilleAgilityDungeon MapZone (SalarinTwistedNPC, in the same file, compiled and not driven), IntType, "
    "core/api/utils/Vector, Quests.kt, MapDistance, ForceMovement, Pulse, Direction, Point, "
    "ClipMaskSupplier, Animation, ForceMoveCtx, EntityFlag, PulseType, Plugin, Initializable and Script.kt (QueueStrength), "
    "compiled with Kotlin 1.8.20/JDK 11. ClimbActionHandler.CLIMB_UP and CLIMB_DOWN, TeleportManager.WILDY_TELEPORT, "
    "ZoneBuilder.configure, Location's regionId, Location's LocationHash packing, constructors, coordinate properties, create, getDistance (both), getDelta, equals, "
    "hashCode, transform(x, y, z), equals(x, y, z) and withinDistance(other, dist), UseWithHandler's type constants, Animator.Priority and the Skills constants are pinned text spliced into adapter "
    "shells (and Skills.SKILL_NAME). Math.random is the JDK's own, its generator seeded per case by reflection. The player (location, setLocation, "
    "animate, the animator's forceAnimation, the impact handler's setDisabledTicks, the update masks, the walking queue's "
    "updateRegion, reset, addPath and queue size, the properties' teleport location, lock, unlock, faceLocation, the "
    "skills' getLevel, getLifepoints and addExperience, the packet dispatch's sendMessage, the pulse manager's run, the "
    "appearance's setAnimations and sync, the settings' run energy, the extensions and the logout listeners), the NPCs "
    "(create, init, walkRadius, sendChat), the barcrawl (isFinished, isStarted, read), the dialogue interpreter's open, "
    "the impact handler's manualHit, graphics, the packet dispatch's sendSceneryAnimation (sendMessages is pinned "
    "text), the achievement diaries (finishTask, getDiary's isComplete and updateTask; DiaryType's constant order), "
    "the dialogue interpreter's sendDialogue, Entity.animate(animation, delay) (its Pulse recorded, not run), "
    "RandomFunction.random(a, b) (the case's \"rf\"), the scenery's rotation, the teleporter's send, "
    "RegionManager.getObject (the case's \"objects\"), the animator's reset, ContentAPI's queueScript (the script kept for "
    "the driver's \"script\" operation, the processor not driven), delayScript, stopExecuting and unlock, ContentAPI's hasRequirement and closeAllInterfaces, the quest repository's isComplete (the case's \"quests\"), the skills' hasLevel, the player's debug and sendMessage, the locks' lockTeleport, UseWithHandler's addHandler, NodeUsageEvent and Item (shells), ContentAPI's handleAutowalkDoor, ClassScanner.definePlugin, Scenery-, Item- and NPCDefinition's handlers, GameWorld's ticks and pulser, "
    "InteractionListener's on, setDest and flagInstant (each registration recorded, the handlers kept for the driver's "
    "\"listener_on\" and \"listener_dest\"), ContentAPI's forceMove, animationCycles (the case's \"cycles\"), inEquipment and "
    "anyInEquipment (the case's \"equipped\"), hasLevelDyn (the case's \"levels\"), inBorders (answered by the box over the "
    "declared location), forceWalk, sendDialogue, sendDialogueLines, replaceScenery, face, visualize, getScenery (the case's "
    "\"objects\"), closeOverlay and closeInterface, the walking queue's addPath(x, y), the interface manager's getSingleTab "
    "(the case's \"single_tab\"), openOverlay, removeTabs, restoreTabs and openTab, PacketRepository.send of MinimapState, "
    "ActivityManager's start and getActivity(...).leave, the pyramid's "
    "service inputs (RegionManager.getObject's rotation and getLocalPlayers (the case's \"local\"), SceneryDefinition's getVarbitID "
    "and VarbitDefinition's forObjectID, getValue and getStartBit (the case's \"object_varbits\", \"varbits\" and \"start_bits\"), "
    "the skills' getStaticLevel (the case's \"static\"), ContentAPI's getVarp, setVarp, playAudio and playJingle, the dialogue "
    "interpreter's sendItemMessage, ClimbActionHandler.climb, the inventory's add, the activity data's isTopGrabbed and "
    "setTopGrabbed, the appearance's setDefaultAnimations, the entity's setDirection, getDirection, getAttribute and setAttribute, "
    "the locks' isMovementLocked, NPC.tick (super), the NPC properties' getSpawnLocation and the AbstractNPC and MapZone shells), the "
    "Brimhaven arena's service inputs (the achievement diaries' getKaramjaGlove (the case's \"glove\"), RandomFunction.randomize "
    "(the case's \"rz\" in order, then 0), HintIconManager's registerHeightHintIcon (the case's \"icon\") and removeHintIcon, the "
    "interface manager's openOverlay and closeOverlay, the entity's removeAttribute, the inventory's add, contains, containsItem "
    "and remove (the case's \"tickets\", \"add\" and \"remove\"), Item.getName (the case's \"names\"), GroundItemManager.create, "
    "MapZone.registerRegion, Region.isActive and assemblePlayerList (the case's \"active\" and \"planes\"), RegionManager.getObject "
    "with the object's type, SceneryBuilder.replace, the scenery's getCharge and setCharge (the case's \"charges\"), the pulse "
    "manager's clear and isMovingPulse (the case's \"moving\"), PacketRepository.send of ClearMinimapFlag and CameraViewPacket, "
    "Projectile.create(start, end, ...).send, Graphics.send at a location, the skills' updateLevel and ComponentDefinition's "
    "setPlugin; StringUtils.formatDisplayName is pinned text), the Werewolf course's service inputs (ContentAPI's "
    "sendNPCDialogue, findLocalNPC and both findLocalNPCs (the case's \"locals\"; the nearest-werewolf sort is the JDK's own "
    "TimSort over the recorded location reads), sendChat, inInventory (the case's \"held\"), removeItem, rewardXP, getDynLevel, "
    "produceGroundItem, spawnProjectile, registerHintIcon (both), clearHintIcon, getAttribute, setAttribute and removeAttribute "
    "(a per-case attribute store, the case's \"store\"), animateScenery, setInterfaceText and openInterface, the settings' weight, "
    "isMale and getUsername (the case's \"weight\", \"male\" and \"username\"), RandomFunction.random(double, double) (the case's "
    "\"rd\"), Kotlin's Random.Default (ThreadLocalRandom seeded per case from \"tlrSeed\"), new NPC(id) with place, setRespawn, "
    "setWalks and clear, RegionManager.isTeleportPermitted (the case's \"blocked\"), AnimationDefinition.forId's duration (the "
    "case's \"durations\") and System.currentTimeMillis (recorded as \"millis\"); Location.transform(Location), "
    "RandomFunction.getSkillSuccessChance and ZoneBorders.forRegion are pinned text), the Brimhaven Dungeon's service inputs "
    "(SkillingTool.getHatchet (the case's \"hatchet\", the tool's animation), the Karamja diary's isComplete() (the case's "
    "\"diary_all\"), the dialogue interpreter's open with its arguments, the pulse manager's run(pulse), ContentAPI's "
    "registerLogoutListener, clearLogoutListener and location (the original bodies)), the Yanille dungeon's service inputs (the "
    "inventory's freeSlots (the case's \"free\", else 28), ContentAPI's applyPoison and addItemOrDrop (each recorded as one "
    "call), Player.sendMessages and Entity.teleport(location) (the original bodies)), and what the sources print (System.out, recorded at the end of "
    "its operation), MovementPulse "
    "(its constructor only), Node.isActive and ContentAPI's sendMessage, animate, animationDuration, teleport, impact, "
    "lock and submitWorldPulse are recording adapters answered from declared case state; they are service inputs, not "
    "ports. The driver calls the handler's methods, the course's handle, getDestination, configure (newInstance(null)), "
    "each shortcut class's newInstance(null) and the handle and getDestination of the handler it put on a definition, "
    "getCourse, flag and the logout listeners, the pyramid zone's configure, enter and move, the course's addConfig and transformLevel, "
    "the Brimhaven arena's configure, enter, leave, interact, move and locationUpdate, the ticket interface's newInstance and handle, "
    "the MovingBlockNPC's init, tick and checkBlock, the Werewolf course's listener lambdas, destination override and queued "
    "scripts' stages, its MapAreas' defineAreaBorders and areaLeave, SkullballCourse's startBall, clearBall, calcTime and calcExp, "
    "SkullballBehavior's tick and onRemoval, and pulse() and stop() of each submitted pulse itself, not Pulse.update() "
    "or a pulse runner (each case starts with the static Animation objects ForceMovement.run raises at their first "
    "priority): nothing here establishes on which ticks a pulse runs, what the walking queue's path is, what a "
    "MovementPulse does, how an option reaches the course, or what a lock does."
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


def between(text, start, end):
    a = text.index(start)
    b = text.index(end, a)
    return text[a:b].rstrip()


def splices():
    location = read(SERVER / "core/game/world/map/Location.kt")
    animator = read(SERVER / "core/game/node/entity/impl/Animator.java")
    hash_start = location.index("    @JvmInline\n    value class LocationHash")
    return {
        "/* SKILL_NAMES */": line(read(SERVER / "core/game/node/entity/skill/Skills.java"), "public static final String[] SKILL_NAME"),
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* LOCATION_CONSTRUCTORS */": between(location, "    @JvmOverloads\n    constructor(x: Int, y: Int, z: Int = 0)", "    constructor(location: Location)"),
        "/* LOCATION_PROPERTIES */": between(location, "    var x: Int", "    companion object {"),
        "/* LOCATION_CREATE */": line(location, "@JvmStatic @JvmOverloads fun create(x: Int, y: Int, z: Int = 0): Location"),
        "/* LOCATION_DISTANCE */": c.method(location, "@JvmStatic fun getDistance(first: Location, second: Location): Double"),
        "/* LOCATION_DELTA */": line(location, "@JvmStatic fun getDelta(location: Location, other: Location): Location"),
        "/* LOCATION_INSTANCE_DISTANCE */": line(location, "fun getDistance(other: Location): Double = getDistance(this, other)"),
        "/* LOCATION_EQUALS */": c.method(location, "override fun equals(other: Any?): Boolean"),
        "/* LOCATION_HASHCODE */": line(location, "override fun hashCode(): Int = hash.hash"),
        "/* LOCATION_TRANSFORM */": line(location, "fun transform(diffX: Int, diffY: Int, z: Int): Location"),
        "/* LOCATION_TRANSFORM_DIRECTION */": line(location, "@JvmOverloads fun transform(dir: Direction, steps: Int = 1): Location"),
        "/* LOCATION_HASH */": c.method(location[hash_start:], "@JvmInline\n    value class LocationHash(val hash: Int) {"),
        "/* PRIORITY */": c.method(animator, "public static enum Priority"),
        "/* LOCATION_EQUALS_XYZ */": line(location, "fun equals(x: Int, y: Int, z: Int): Boolean"),
        "/* LOCATION_WITHIN_DISTANCE */": c.method(location, "@JvmOverloads fun withinDistance(other: Location, dist: Int = MapDistance.RENDERING.distance): Boolean"),
        "/* USE_WITH_TYPES */": "\n".join(line(read(SERVER / "core/game/interaction/UseWithHandler.java"), f"public static final int {t}_TYPE") for t in ["ITEM", "NPC", "OBJECT", "PLAYER"]),
        "/* WILDY_TELEPORT */": line(read(SERVER / "core/game/node/entity/player/link/TeleportManager.java"), "public static final int WILDY_TELEPORT"),
        "/* CLIMB_UP */": line(read(SERVER / "core/game/global/action/ClimbActionHandler.java"), "public static final Animation CLIMB_UP"),
        "/* CLIMB_DOWN */": line(read(SERVER / "core/game/global/action/ClimbActionHandler.java"), "public static final Animation CLIMB_DOWN"),
        "/* LOCATION_REGION_ID */": line(location, "val regionId: Int get()"),
        "/* FORMAT_DISPLAY_NAME */": c.method(read(SERVER / "core/tools/StringUtils.java"), "public static String formatDisplayName(String name)"),
        "/* LOCATION_TRANSFORM_LOCATION */": line(location, "fun transform(l: Location): Location"),
        "/* SKILL_SUCCESS_CHANCE */": c.method(read(SERVER / "core/tools/RandomFunction.java"), "public static double getSkillSuccessChance(double low, double high, int level)"),
        "/* FOR_REGION */": c.method(read(SERVER / "core/game/world/map/zone/ZoneBorders.java"), "public static ZoneBorders forRegion(int regionId)"),
        "/* ZONE_CONFIGURE */": c.method(read(SERVER / "core/game/world/map/zone/ZoneBuilder.java"), "public static void configure(MapZone zone)"),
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
                      [ROOT / "runs/crafting-lights-oracle/json-simple-1.1.1.jar", ROOT / "runs/herblore-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/crafting-lights-oracle/ConstLib-1.4.28.jar", ROOT / "runs/herblore-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/agility"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Agility fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original agility cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original agility cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
