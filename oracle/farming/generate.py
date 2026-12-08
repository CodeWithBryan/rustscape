"""Unmodified farming sources (Patch, Plantable, PatchType, CompostType, FarmingPatch, CropGrowth) over a recording world.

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
RUN = ROOT / "runs/farming-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/skill/farming/Patch.kt",
    "content/global/skill/farming/Plantable.kt",
    "content/global/skill/farming/PatchType.kt",
    "content/global/skill/farming/CompostType.kt",
    "content/global/skill/farming/FarmingPatch.kt",
    "content/global/skill/farming/timers/CropGrowth.kt",
    "core/tools/TickUtils.kt",
    "content/global/skill/farming/UseWithPatchHandler.kt",
    "content/global/skill/farming/PatchRaker.kt",
    "content/global/skill/farming/CropHarvester.kt",
    "content/global/skill/farming/InspectionHandler.kt",
    "content/global/skill/farming/HealthChecker.kt",
    "content/global/skill/farming/FruitAndBerryPicker.kt",
    "content/global/skill/farming/FruitTreeChopper.kt",
    "content/global/skill/farming/CompostBin.kt",
    "content/global/skill/farming/CompostBins.kt",
    "content/global/skill/farming/CompostBinOptionHandler.kt",
    "content/global/skill/farming/UseWithBinHandler.kt",
    "content/global/skill/farming/timers/Compost.kt",
    "core/api/InputType.kt",
    "content/global/skill/farming/ToolLeprechaunInterface.kt",
    "content/global/skill/farming/LeprechaunNoter.kt",
    "content/global/skill/farming/ToolLeprechaunHandler.kt",
    "core/tools/DialogueConst.kt",
    "core/game/dialogue/DialogueTopic.kt",
    "content/global/skill/farming/Farmers.kt",
    "content/global/skill/farming/FarmerPayOptionHandler.kt",
    "content/global/skill/farming/FarmerPayOptionDialogue.kt",
    "content/global/skill/farming/DigUpPatchDialogue.kt",
    "content/global/skill/farming/BasketsAndSacks.kt",
    "content/global/skill/farming/SackBasketOptionHandler.kt",
    "content/global/skill/farming/SeedOnPlantPot.kt",
    "content/global/skill/farming/Seedling.kt",
    "content/global/skill/farming/Stump.kt",
    "content/global/skill/farming/timers/SeedlingGrowth.kt",
    "content/global/skill/farming/timers/StumpGrowth.kt",
    "content/global/skill/farming/FarmingPatchZone.kt",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/tools/RandomFunction.java",
    "core/tools/SystemLogger.kt",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/system/timer/RSTimer.kt",
    "core/game/system/timer/PersistTimer.kt",
    "core/game/node/entity/player/Player.java",
    "core/game/node/item/Item.java",
    "core/api/ApiExtensions.kt",
    "core/tools/Globals.kt",
    "core/tools/StringUtils.java",
    "content/global/skill/summoning/familiar/GiantEntNPC.java",
    "core/game/system/task/Pulse.java",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/OptionHandler.java",
    "content/data/Quests.kt",
    "core/game/node/entity/player/link/diary/AchievementDiaryManager.java",
    "core/game/world/update/flag/context/Animation.java",
    "content/data/skill/SkillingTool.java",
    "content/global/skill/summoning/familiar/WolpertingerNPC.java",
    "core/game/interaction/InterfaceListener.kt",
    "content/minigame/vinesweeper/Vinesweeper.kt",
    "core/cache/def/impl/NPCDefinition.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/api/MapArea.kt",
    "core/api/TickListener.kt",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/Entity.java",
]
# The patch and bin maps' order follows identity hashes, which follow the
# JVM build and its run (the CDS archive, the GC, the JIT, the processor
# count): hashCode=2 gives every object the identity hash 1, so the maps
# keep the order HashMap's own code gives equal hashes on every JVM.
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged Patch, Plantable, PatchType, CompostType, FarmingPatch, CropGrowth and core.tools.TickUtils, "
    "compiled with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact and json-simple 1.1.1. "
    "RandomFunction.random(int), RandomFunction.roll and SceneryDefinition.getChildObjectAtIndex are pinned text spliced "
    "into adapter shells; RandomFunction.RANDOM returns the case's declared draws. getVarbit/setVarbit (a plain store per "
    "varbit id: the masks of the variables library are not exercised), log, getOrStartTimer (the player's one CropGrowth, "
    "registered with beforeRegister/onRegister when missing), Player (username, debug), Item and the patch scenery "
    "definitions (a synthetic table the first case declares) are recording adapters. java.lang.System.currentTimeMillis "
    "and java.time.LocalTime.now are shadowed by same-package adapter objects that answer the case's clock. RSTimer and "
    "PersistTimer are adapter shells without the timer manager: registration order, the manager's process loop, soft "
    "timers and the save file around the timer's own JSON are not covered. The HashMap order of the patch map is the "
    "original's and is recorded; the native replay iterates in that order. UseWithPatchHandler, PatchRaker, CropHarvester, "
    "InspectionHandler, HealthChecker, FruitAndBerryPicker and FruitTreeChopper are unchanged too (SkillingTool.getHatchet "
    "answers a declared hatchet animation; RandomFunction.random(int, int) is spliced); prependArticle, StringUtils.plusS, Int.asItem, IntProgression.toIntArray, submitIndividualPulse, "
    "runTask and GiantEntNPC.modifyFarmingReward are pinned text spliced into adapter shells. CompostBin, CompostBins, "
    "the Compost timer, CompostBinOptionHandler and UseWithBinHandler are unchanged too (RandomFunction.random(int, int) "
    "spliced; the bin definitions are the synthetic table's; SceneryDefinition.handlers records each put; "
    "player.inventory.isFull is a declared flag and inventory.add records its call). Their services are "
    "recording adapters: messages, dialogue, animation (durations declared), audio, faceLocation, the inventory (held "
    "amounts; hasSpaceFor a declared flag), experience, the level, hasRequirement (a declared flag, its messages not "
    "covered), openDialogue, the Seers' diary, the familiar, queueScript/delayScript/stopExecuting and the pulse "
    "manager. The driver calls each pulse's pulse() and each script's stages itself: the pulse runner, the script "
    "processor's timing and the walk to the patch are not covered, nor is any live world behaviour. "
    "ToolLeprechaunInterface, LeprechaunNoter and ToolLeprechaunHandler and core.api.InputType are unchanged too: the "
    "InterfaceListener registry and the input dialogue are recording adapters (the driver calls the stored listeners and "
    "the input handler itself), inventory.toArray answers declared slots, the item definitions declared names, noted flags "
    "and notes, freeSlots a declared number; openSingleTab, closeTabInterface, openInterface, sendDialogues, "
    "sendItemDialogue and Vinesweeper.VinesweeperTeleport.teleport record their calls. The three leprechaun dialogues are "
    "content-kit oracles of their own. Farmers, FarmerPayOptionHandler and FarmerPayOptionDialogue are unchanged too, with "
    "core.tools.DialogueConst and core.game.dialogue.DialogueTopic: DialogueFile is an adapter that records npc, player, "
    "dialogue, end and showTopics (the topics it shows; the interpreter's option interface and the topic choice are not "
    "covered: the driver sets the stage the choice would and calls handle), InteractionListener.on records its options and "
    "keeps the handler, openDialogue of a DialogueFile records its class and NPC, ContentAPI note is spliced, "
    "getQuestStage answers a declared stage and Player.isMale a declared flag. DigUpPatchDialogue is unchanged too: "
    "DialoguePlugin is an adapter with its player and stage fields and a recorded end(); sendDialogueOptions records its "
    "title and options; the driver calls open with the patch and handle with a button, and runs the queued script's stages. BasketsAndSacks and SackBasketOptionHandler are unchanged too: ItemDefinition "
    "is an adapter whose handler map records each put; the inventory's remove(Item) (false when the id is not held, true "
    "for an amount below 1 of a held id), contains, getAmount and hasSpaceFor (a declared flag) answer the declared "
    "amounts, add and player.sendMessage are recorded. SeedOnPlantPot.kt (SeedlingListener), Seedling, Stump and the "
    "SeedlingGrowth and StumpGrowth timers are unchanged too: InteractionListener.onUseWith keeps each registration for the "
    "driver, which calls a handler with the two items; Container.get(Item) answers the first of the case's declared slots "
    "holding the id, replace records its call; player.bank answers declared amounts and records remove and add. The "
    "driver starts, runs, saves and parses the timers itself (the timer manager's registration, soft-timer handling and "
    "the save file around each timer's JSON are not covered); StumpGrowth's getPatchFor and regrowIfTreeStump are the "
    "unchanged FarmingPatch and Patch. FarmingPatchZone and its SpiritDialogue are unchanged too: MapArea and "
    "TickListener are adapter interfaces with the members the zone overrides (the MapZone, its registration, "
    "restrictions and zoneMaps are not covered: the driver calls defineAreaBorders, areaEnter, areaLeave and tick "
    "itself); ZoneBorders' four-corner constructor and forRegion and ContentAPI getRegionBorders are spliced; "
    "getStatLevel, Player.isArtificial and Player.location of the case's zone players answer declared entries; the NPC's "
    "location, init, moveStep and face, openDialogue and poofClear are recorded (spawning, the step's direction, the "
    "dialogue interface and the poof pulse are not covered). The players map's order under the pinned identity hash is "
    "read by reflection and recorded."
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
    zone = read(SERVER / "core/game/world/map/zone/ZoneBorders.java")
    random = read(SERVER / "core/tools/RandomFunction.java")
    api = read(SERVER / "core/api/ContentAPI.kt")
    return {
        "/* RANDOM_MAX */": c.method(random, "public static final int random(int maxValue)"),
        "/* ROLL */": c.method(random, "public static boolean roll(int chance)"),
        "/* RANDOM_RANGE */": c.method(random, "public static final int random(int a, int b)"),
        "/* MODIFY_FARMING_REWARD */": c.method(read(SERVER / "content/global/skill/summoning/familiar/GiantEntNPC.java"), "public void modifyFarmingReward(FarmingPatch fPatch, Item reward)"),
        "/* PLUS_S */": c.method(read(SERVER / "core/tools/StringUtils.java"), "public static String plusS(String word)"),
        "/* PREPEND_ARTICLE */": c.method(read(SERVER / "core/tools/Globals.kt"), "fun prependArticle(noun : String) : String"),
        "/* AS_ITEM */": c.method(read(SERVER / "core/api/ApiExtensions.kt"), "fun Int.asItem() : Item"),
        "/* INT_PROGRESSION_TO_INT_ARRAY */": c.method(read(SERVER / "core/api/ApiExtensions.kt"), "fun IntProgression.toIntArray(): IntArray"),
        "/* SUBMIT_INDIVIDUAL_PULSE */": c.method(api, "fun submitIndividualPulse(entity: Entity, pulse: Pulse)"),
        "/* RUN_TASK */": c.method(api, "fun runTask(entity: Entity, delay: Int = 0, repeatTimes: Int = 1, task: () -> Unit)"),
        "/* NOTE */": c.method(api, "fun note(item: Item): Item"),
        "/* GET_REGION_BORDERS */": c.method(api, "fun getRegionBorders(regionId: Int): ZoneBorders").replace(
            "ZoneBorders", "core.game.world.map.zone.ZoneBorders"),
        "/* ZONE_BORDERS_CONSTRUCTOR */": c.method(zone, "public ZoneBorders(int x1, int y1, int x2, int y2)"),
        "/* FOR_REGION */": c.method(zone, "public static ZoneBorders forRegion(int regionId)"),
        "/* CHILD_AT_INDEX */": c.method(read(SERVER / "core/cache/def/impl/SceneryDefinition.java"), "public SceneryDefinition getChildObjectAtIndex (int index)"),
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
    folder = ROOT / "fixtures/farming"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Farming fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original farming cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original farming cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
