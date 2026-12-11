"""Unmodified skill-side item handlers (pickaxe repair, granite splitting, ...) over a recording world.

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
RUN = ROOT / "runs/skill-items-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/skill/gather/PickaxeRepairPlugin.kt",
    "content/global/handlers/item/withitem/GraniteSplittingPlugin.java",
    "content/global/skill/smithing/DragonShieldDialogue.java",
    "content/region/asgarnia/trollheim/handlers/gwd/GodswordDialogue.java",
    "core/api/Container.kt",
    "content/global/handlers/item/withobject/AmmoMouldOnFurnace.kt",
    "content/data/Quests.kt",
    "core/game/interaction/IntType.kt",
    "core/game/system/task/Pulse.java",
    "content/global/skill/smithing/BarbSpearListener.kt",
    "content/global/skill/smithing/BarbSpearPulse.kt",
    "content/region/kandarin/quest/barbariantraining/BarbarianTraining.kt",
    "content/global/skill/fletching/log/GrammarHelpers.kt",
    "content/region/morytania/phas/handlers/BoneGrinderListener.kt",
    "content/region/morytania/phas/handlers/EctoplasmFillPlugin.java",
    "content/global/skill/prayer/Bones.kt",
    "content/global/handlers/item/withobject/SpiritShieldBlessListener.kt",
    "content/region/morytania/phas/dialogue/GhostDiscipleDialogue.java",
    "content/region/morytania/phas/handlers/TokenCollectOption.java",
    "content/global/handlers/item/withitem/CalquatKeg.kt",
    "content/global/handlers/item/withitem/WatermelonOnSack.kt",
    "content/global/handlers/item/withitem/HaySackOnSpear.kt",
    "content/global/handlers/item/withitem/OilFishingRodListener.kt",
    "content/global/handlers/item/withitem/GodswordHiltAttachPlugin.java",
    "content/global/handlers/item/GodswordDismantlePlugin.java",
    "content/global/handlers/item/withitem/FirelighterPlugin.java",
    "content/global/handlers/item/withitem/LavaScalePlugin.java",
    "content/global/handlers/item/withitem/PoisonedWeaponListeners.kt",
    "core/api/ApiExtensions.kt",
    "content/global/handlers/item/withitem/ImpJarCreatePlugin.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "content/global/handlers/item/withitem/FruitCutting.kt",
    "core/tools/DialogueConst.kt",
    "content/global/handlers/item/BoltPouchListener.kt",
    "content/global/handlers/iface/BoltPouchInterface.kt",
    "core/api/EquipmentSlot.kt",
    "content/global/handlers/iface/FurClothingInterface.kt",
    "core/game/component/ComponentPlugin.java",
    "core/tools/Globals.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/container/Container.java",
    "core/game/node/entity/player/Player.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/node/entity/skill/Skills.java",
    "content/global/skill/skillcapeperks/SkillcapePerks.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/dialogue/SkillDialogueHandler.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/node/Node.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/world/map/Location.kt",
    "core/tools/StringUtils.java",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/impl/PulseType.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/PulseRunner.kt",
    "core/game/node/entity/player/link/GlobalData.java",
    "content/region/morytania/phas/handlers/PhasmatysZone.java",
    "core/game/world/repository/Repository.kt",
    "core/game/dialogue/DialogueAction.java",
    "core/game/interaction/OptionHandler.java",
    "core/cache/def/impl/NPCDefinition.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/dialogue/EmptyPlugin.kt",
    "core/game/global/action/EquipHandler.kt",
    "core/game/interaction/InterfaceListener.kt",
    "core/tools/SystemLogger.kt",
    "core/game/component/Component.java",
    "core/game/node/entity/impl/GameAttributes.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/container/access/InterfaceContainer.java",
    "core/game/node/entity/player/link/diary/AchievementDiaryManager.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8", "-Duser.language=en",
             "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged PickaxeRepairPlugin, GraniteSplittingPlugin, DragonShieldDialogue, GodswordDialogue, "
    "AmmoMouldOnFurnace, BarbSpearListener, BarbSpearPulse, BarbarianTraining and GrammarHelpers with Quests, IntType, "
    "Pulse, NodeUsageEvent, core.api.Container, Plugin and Initializable, compiled with Kotlin 1.8.20/JDK 11 against the pinned "
    "ConstLib 1.4.28 artifact. Player (lock, animate, the skills' addExperience, the dialogue interpreter's sendDialogue), "
    "Item, the inventory (a map of amounts: a removal succeeds when at least the amount is held, an addition succeeds while "
    "the case's declared room lasts, contains/containItems/inInventory compare the amount held, freeSlots is the case's "
    "declared answer), the packet dispatch's sendMessage, the ContentAPI functions (playAudio, inInventory, lock, animate, "
    "removeItem, addItem, rewardXP) and SkillcapePerks.isActive (the case's `perk`) are recording adapters whose results "
    "come from declared case state; they are service inputs, not ports. DialoguePlugin is an adapter holding player, "
    "interpreter and stage with a recorded end(): the interpreter's open, close and Continue dispatch are not covered (the "
    "driver calls newInstance(player), open(args) and handle(interface, button) itself). UseWithHandler is an adapter with "
    "the type constants, the allowed nodes and a recorded addHandler: its run (the lookup by either item, the allowed-node "
    "test, the one-tick pulse) is not covered. The driver calls a plugin's handle with an event of two items it names. No "
    "live world, original Container arithmetic or item definition behaviour is established by this corpus. "
    "InteractionListener (onUseWith kept for the driver, which finds the registration by used item and scenery id and "
    "calls its lambda), SkillDialogueHandler (open recorded with the type and items; getName's body and the SkillDialogue "
    "constants and forLength spliced from the pinned source), StringUtils (isPlusN and formatDisplayName spliced), "
    "SkillPulse (the pinned constructor, start, pulse and stop spliced), the pulse managers (submitIndividualPulse "
    "recorded; pulseManager.run recorded, then start()), the interface manager's close, the packet dispatch's sendString "
    "and sendAngleOnInterface, getAttribute/setAttribute (the case's `attrs`), isQuestComplete (the case's `quests`), "
    "getDynLevel (the case's `level`), face, sendDialogue, sendMessage, amountInInventory, the item names (the case's "
    "`names`) and Location/Scenery are adapters; the driver calls create, getAll, getName, pulse and stop itself. "
    "BoneGrinderListener, EctoplasmFillPlugin, Bones and SpiritShieldBlessListener are compiled unchanged and "
    "PhasmatysZone's worship spliced; the attribute store, the animation durations (the case's `durations`), the "
    "pulse type, the world's pulser (recorded, kept for the driver), forceWalk/stopWalk, the inventory's slots (the "
    "case's `slots`), the ecto charges (the case's `ecto`), hasLevelDyn (the case's `levels`), sendDialogueOptions, "
    "addDialogueAction (kept: the driver's `action` op clicks it), sendItemDialogue, the username (the case's "
    "`username`) and Repository.sendNews are adapters. "
    "GhostDiscipleDialogue and TokenCollectOption are compiled unchanged; the plugin's npc/player/options (recorded, "
    "the npc's null field marked), DialogueInterpreter.open (recorded, then the key's plugin opened as the original "
    "interpreter does), hasSpaceFor (the case's `space`), the player's plane (the case's `z`), NPCDefinition's "
    "handler map, OptionHandler and the NPC are adapters. "
    "CalquatKeg, WatermelonOnSack, HaySackOnSpear and OilFishingRodListener are compiled unchanged; getStatLevel (the "
    "case's `levels`) and the player's Animator are adapters, and the driver's `useItem` looks the pair up as "
    "InteractionListeners.run does (as registered, else flipped). GodswordHiltAttachPlugin and GodswordDismantlePlugin "
    "are compiled unchanged; the inventory's containsItem, replace (the case's `slots`: an event item is its slot's "
    "object when the slot holds its id), update, getNew and freeSlot, and ItemDefinition's handler map are adapters. "
    "FirelighterPlugin and LavaScalePlugin (with the AntifireMakePlugin its newInstance defines through the "
    "ClassScanner.definePlugin adapter) are compiled unchanged; RandomFunction.random(a, b) answers the case's `rolls`, "
    "and getAmount and sendMessages are adapters. Events with an amount of 0 are not exercised. "
    "PoisonedWeaponListeners is compiled unchanged with core/api/ApiExtensions.kt (its Collection<IntArray>.toIntArray); "
    "addItemOrDrop is recorded only (its stack split and ground drop are not modelled). "
    "ImpJarCreatePlugin is compiled unchanged; getVarp/setVarp (the case's `varp`), the inventory's replace(item, slot) "
    "and UseWithHandler.getValidChildren (5908's cache children 5909 and 5910, declared) are adapters. "
    "FruitCutting (FruitCuttingListener and FruitCuttingDialogue) is compiled unchanged with DialogueConst; DialogueFile "
    "is an adapter holding player and stage, and openDialogue of a file loads the player, keeps the file and calls "
    "handle(0, -1) as the interpreter's open (EmptyPlugin's handle(0, 0), the button less one) does: the interpreter's own handle (end-of-dialogue test, "
    "topics, the option event) is not covered (the driver's `fileNext` calls the file's handle itself with the button the file receives, the clicked child less one). getItemName "
    "(the case's `names`), setInterfaceText, sendItemOnInterface, openInterface and closeInterface are recorded adapters. "
    "BoltPouchListener and BoltPouchInterface are compiled unchanged with EquipmentSlot; InterfaceListener (on and "
    "onOpen kept for the driver's `ifaceButton` and `ifaceOpen`), the item `on` options (the driver's `itemOn`), "
    "getVarbit/setVarbit (the case's `varbits`, the definition's mask not modelled), removeAttribute (the key as "
    "given; GameAttributes' \"/save:\" stripping is the live attribute store's), produceGroundItem (recorded), the "
    "equipment's AMMO slot (the case's `ammo`: getItemFromEquipment, amountInEquipment, replaceSlot, the equipment's "
    "add answering the case's `equip`), EquipHandler.unequip (recorded; it takes the ammo off unless the case's "
    "`unequip` is false), ItemDefinition.hasRequirement (the case's `req`), sendDestroyItem, log and the player's name "
    "are adapters. FurClothingInterface is compiled unchanged with ComponentPlugin and Globals (colorize); "
    "ComponentDefinition.put (recorded, and kept for the driver's `componentOpen` and `componentHandle`, which call the "
    "plugin's open and handle as Component.open and the interface's button dispatch would), "
    "InterfaceContainer.generateItems (recorded with its items), the diary manager's finishTask (recorded; DiaryType "
    "an enum of the original's constants) and kotlinx.coroutines' GlobalScope.launch are adapters: launch runs its "
    "block in line, to its end, where the original's runs on a coroutine thread beside the caller."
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
    dialogue = read(SERVER / "core/game/dialogue/SkillDialogueHandler.kt")
    strings = read(SERVER / "core/tools/StringUtils.java")
    pulse = read(SERVER / "core/game/node/entity/skill/SkillPulse.java")
    zone = read(SERVER / "content/region/morytania/phas/handlers/PhasmatysZone.java")
    constants = re.findall(r"^\s+([A-Z_]+\(\d+, \d+, \d+\)) \{$", dialogue, re.M)
    if len(constants) != 6:
        raise RuntimeError("SkillDialogue constants differ from the six this adapter expects")
    return {
        "/* SKILL_DIALOGUE_CONSTANTS */": ", ".join(constants),
        "/* FOR_LENGTH */": c.method(dialogue, "fun forLength(length2: Int): SkillDialogue?"),
        "/* IS_PLUS_N */": c.method(strings, "public static boolean isPlusN(String word)"),
        "/* FORMAT_DISPLAY_NAME */": c.method(strings, "public static String formatDisplayName(String name)"),
        "/* CONSTRUCTOR */": c.method(pulse, "public SkillPulse(Player player, T node)"),
        "/* START */": c.method(pulse, "public void start()"),
        "/* PULSE */": c.method(pulse, "public boolean pulse()"),
        "/* STOP */": c.method(pulse, "public void stop()"),
        "/* WORSHIP */": c.method(zone, "private void worship(Player player)"),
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
    folder = ROOT / "fixtures/skill-items"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Skill items fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original skill item cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original skill item cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
