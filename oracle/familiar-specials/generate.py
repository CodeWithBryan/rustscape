"""Unmodified combat familiar classes (their constructors, getIds and special moves with the pulses they submit) over a recording world.

Java is the test oracle only. --check never rewrites the fixture.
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

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / "runs/familiar-specials-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("summoning_generate", ROOT / "oracle/summoning/generate.py")
summoning = importlib.util.module_from_spec(spec)
spec.loader.exec_module(summoning)
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

FAMILIAR = "content/global/skill/summoning/familiar/"
UNMODIFIED = [
    FAMILIAR + "SpiritWolfNPC.java",
    FAMILIAR + "DreadfowlNPC.java",
    FAMILIAR + "IronTitanNPC.java",
    FAMILIAR + "SteelTitanNPC.java",
    FAMILIAR + "ThornySnailNPC.java",
    FAMILIAR + "ArcticBearNPC.java",
    FAMILIAR + "SpiritJellyNPC.java",
    FAMILIAR + "SpiritLarupiaNPC.java",
    FAMILIAR + "MinotaurFamiliarNPC.java",
    FAMILIAR + "AlbinoRatNPC.java",
    FAMILIAR + "GraniteCrabNPC.java",
    FAMILIAR + "GraniteLobsterNPC.java",
    FAMILIAR + "IbisNPC.java",
    FAMILIAR + "MagpieNPC.java",
    FAMILIAR + "EvilTurnipNPC.java",
    FAMILIAR + "SpiritKyattNPC.java",
    FAMILIAR + "AbyssalLurkerNPC.java",
    FAMILIAR + "AbyssalParasiteNPC.java",
    FAMILIAR + "BarkerToadNPC.java",
    FAMILIAR + "BullAntNPC.java",
    FAMILIAR + "SpiritTerrorbirdNPC.java",
    FAMILIAR + "WarTortoiseNPC.java",
    FAMILIAR + "SpiritKalphiteNPC.java",
    FAMILIAR + "KaramthulhuOverlordNPC.java",
    FAMILIAR + "LavaTitanNPC.java",
    FAMILIAR + "PrayingMantisNPC.java",
    FAMILIAR + "SpiritDagannothNPC.java",
    FAMILIAR + "SwampTitanNPC.java",
    FAMILIAR + "TalonBeastNPC.java",
    FAMILIAR + "GiantEntNPC.java",
    FAMILIAR + "ObsidianGolemNPC.java",
    FAMILIAR + "WolpertingerNPC.java",
    FAMILIAR + "ElementalTitanNPC.java",
    FAMILIAR + "FireTitanNPC.java",
    FAMILIAR + "IceTitanNPC.java",
    FAMILIAR + "MossTitanNPC.java",
    FAMILIAR + "GeyserTitanNPC.java",
    FAMILIAR + "HoneyBadgerNPC.java",
    FAMILIAR + "VampireBatNPC.java",
    FAMILIAR + "SpiritMosquitoNPC.java",
    FAMILIAR + "DesertWyrmNPC.java",
    FAMILIAR + "StrangerPlantNPC.java",
    FAMILIAR + "CockatriceFamiliarNPC.java",
    FAMILIAR + "BloatedLeechNPC.java",
    FAMILIAR + "UnicornStallionNPC.java",
    FAMILIAR + "SpiritTzKihNPC.java",
    FAMILIAR + "SmokeDevilNPC.java",
    FAMILIAR + "RavenousLocustNPC.java",
    FAMILIAR + "SpiritScorpionNPC.java",
    FAMILIAR + "GiantChinchompaNPC.java",
    FAMILIAR + "ForgeRegentNPC.java",
    FAMILIAR + "VoidFamiliarNPC.java",
    FAMILIAR + "SpiritSpiderNPC.java",
    FAMILIAR + "MacawNPC.java",
    FAMILIAR + "FruitBatNPC.java",
    FAMILIAR + "SpiritCobraNPC.java",
    FAMILIAR + "PackYakNPC.java",
    FAMILIAR + "BunyipNPC.java",
    FAMILIAR + "PyreLordNPC.java",
    FAMILIAR + "AbyssalTitanNPC.kt",
    FAMILIAR + "SpiritGraahkNPC.kt",
    "content/global/skill/gather/mining/MiningNode.java",
    "content/global/skill/firemaking/Log.java",
    FAMILIAR + "BeaverNPC.java",
    FAMILIAR + "CompostMoundNPC.java",
    FAMILIAR + "HydraNPC.java",
    "core/game/node/item/WeightedChanceItem.java",
    FAMILIAR + "FamiliarSpecial.java",
    "core/game/node/entity/skill/SkillBonus.java",
    "core/game/system/task/Pulse.java",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    FAMILIAR + "Familiar.java",
    FAMILIAR + "BurdenBeast.java",
    FAMILIAR + "Forager.java",
    "content/global/skill/fishing/Fish.kt",
    "content/global/skill/crafting/gem/Gems.java",
    "core/game/node/item/GroundItemManager.java",
    "core/game/world/map/RegionManager.kt",
    "core/api/ContentAPI.kt",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/impl/Projectile.java",
    "core/game/node/entity/combat/equipment/WeaponInterface.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/world/map/Direction.java",
    "core/game/world/map/Location.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/world/update/flag/context/Graphics.java",
    "core/game/container/impl/EquipmentContainer.java",
    "core/game/container/Container.java",
    "content/data/consumables/Consumables.java",
    "core/tools/RandomFunction.java",
    "core/game/node/entity/player/link/PacketDispatch.java",
    "content/global/skill/summoning/SummoningScroll.java",
    "content/global/skill/cooking/CookableItems.java",
    "content/global/skill/crafting/jewellery/JewelleryCrafting.java",
    "core/api/Container.kt",
    "core/cache/def/impl/ItemDefinition.java",
    "core/game/node/item/Item.java",
    "core/game/consumable/Consumable.java",
    "core/game/node/entity/player/info/PlayerMonitor.kt",
    "core/game/dialogue/DialogueInterpreter.java",
    "content/global/skill/farming/FarmingPatch.kt",
    "content/global/skill/farming/Patch.kt",
    "content/global/skill/farming/CompostBins.kt",
    "content/global/skill/farming/CompostBin.kt",
    "content/global/skill/summoning/familiar/FamiliarManager.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/world/map/path/Pathfinder.java",
]
JVM_FLAGS = ["-Xmx512m", "--add-opens", "java.base/java.util=ALL-UNNAMED", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8", "-Duser.language=en",
             "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged SpiritWolfNPC, ThornySnailNPC, ArcticBearNPC, SpiritJellyNPC, SpiritLarupiaNPC and MinotaurFamiliarNPC "
    "(its six inner classes and bullRush), the skilling familiars AlbinoRatNPC, GraniteCrabNPC, GraniteLobsterNPC, IbisNPC, "
    "MagpieNPC, EvilTurnipNPC and SpiritKyattNPC, FamiliarSpecial, SkillBonus, Pulse, Plugin and Initializable, compiled with JDK 11 "
    "against the pinned ConstLib 1.4.28 artifact. The Skills ids, WeaponInterface's style constants and "
    "Direction.getLogicalDirection are pinned text spliced verbatim; the Fish constants' item ids and experience and the "
    "Gems constants' uncut ids are spliced from the pinned Fish.kt and Gems.java. Familiar, BurdenBeast and Forager are "
    "recording adapters (Forager keeps the original produceItem(), handlePassiveAction and getRandom bodies; its "
    "produceItem(item) records one event and answers from the case): their "
    "constructors record the arguments the class passes, and canCombatSpecial, canAttack, visualizeSpecialMove, sendFamiliarHit, "
    "projectile, init, startFollowing, call and getSpawnLocation record one event and answer from the case (world/familiars' own "
    "corpus covers their bodies). Entity's faceTemporary, visualize, animate and graphics, Skills' getStaticLevel and updateLevel, "
    "ImpactHandler.handleImpact, Entity.lock, Skills' updateLevel(skill, amount), heal and addExperience, "
    "Familiar.isOwnerAttackable, GroundItemManager.create, RegionManager.getObject (the case's declared tiles), BattleState, the swing handler's isAccurateImpact, the combat pulse's setNextAttack, "
    "Projectile.magic/ranged with setSpeed and send, Pathfinder.find with Path.walk, ContentAPI's playAudio and stun, "
    "RandomFunction.random and randomize (the case's declared draws), GameWorld's pulser (which keeps each submitted pulse), "
    "the owner's packet dispatch, the cutscene's stop and the wolf dialogue's handle are recording adapters whose results come "
    "from declared case state; they are service inputs, not ports. The driver constructs the class's prototype as the class "
    "scan does, then construct(owner, id) (reporting getIds, getText, isPoisonImmune, getCombatStyle and the boosts), calls "
    "specialMove with a FamiliarSpecial of the case's target (an NPC, a player, a plain node or null) and runs the submitted "
    "pulses' pulse() in order; for a forager it also calls handlePassiveAction, produceItem() and getRandom, and "
    "visualizeSpecialMove for every class. Nothing here establishes the live combat, projectiles, walking or stun behaviour. "
    "The unchanged classes listed in the sources besides these (the 32 of specials/other.rs and BloatedLeechNPC, "
    "UnicornStallionNPC, SpiritTzKihNPC and SmokeDevilNPC, with Skills.SKILL_NAME spliced verbatim) are driven the same way; "
    "ContentAPI's curePoison and removeTimer, Skills.getLevel (per slot when the case declares dynamicLevels), "
    "RegionManager.getLocalEntities (the case's declared entity keys, a new mutable list) and Familiar.canCombatSpecial with "
    "and without its message flag (the case's combatable keys when declared) are recording adapters too; the classes' "
    "configureFamiliar plugins are not called. RavenousLocustNPC, SpiritScorpionNPC (with adjustPlayerBattle), "
    "GiantChinchompaNPC (with onAttack), ForgeRegentNPC and the four classes of VoidFamiliarNPC (callToArms, the shifter's "
    "adjustPlayerBattle, the spinner's handleFamiliarTick) are driven the same way, with EquipmentContainer's slot constants "
    "spliced verbatim; a player's inventory and equipment (toArray, get, freeSlots, remove, add), Item.getName, "
    "Consumables.getConsumableById, GameWorld.getTicks, Projectile.create, Entity's lock(), unlock, sendChat, "
    "Familiar.executeSpecialMove and dismiss, and the declared BattleState of adjustPlayerBattle are recording adapters too; "
    "a pulse the driver runs again is the same object (its counter kept). SpiritSpiderNPC (its handleFamiliarTick and "
    "egg drops), MacawNPC and FruitBatNPC (with WeightedChanceItem unchanged and RandomFunction.rollWeightedChanceTable "
    "spliced verbatim) are driven the same way; RegionManager.isTeleportPermitted (false on the case's blocked tiles), "
    "the packet dispatch's sendPositionedGraphic, the owner's setAttribute, Entity.animate(animation, delay) and "
    "Location.equals are recording adapters, and java.util.Collections' shuffle source is replaced per case by "
    "new Random(the case's shuffleSeed) through reflection (--add-opens java.base/java.util). "
    "SpiritCobraNPC, PackYakNPC, BunyipNPC and PyreLordNPC are driven with an inventory item as the special's node and item (the item adapter is a node with the case's slot; its definition's BANKABLE, isUnnoted and getNoteChange answer from the case), a player node and null; Container.replace, ContentAPI addItem and removeItem, PlayerMonitor.log, the dialogue interpreter's close, CookableItems.forId, Consumable.getHealthEffectValue, JewelleryCrafting.open and the familiar's NPC tick (before the bunyip's own tick body) are recording adapters; SummoningScroll's winter storage item id is spliced. "
    "The Kotlin classes AbyssalTitanNPC and SpiritGraahkNPC are compiled unchanged with the pinned Kotlin 1.8.20 compiler (the "
    "core.api ContentAPI adapter is Kotlin, so the Java classes reach it as ContentAPIKt) and driven the same way; ContentAPI's "
    "amountInInventory keeps its body over the inventory adapter, whose getAmount (the case's amounts), the beast's container "
    "(getAmount, remove) and the bank's hasSpaceFor are recording adapters. "
    "GiantEntNPC's and BunyipNPC's configureFamiliar use-with handlers are driven through configureFamiliar (UseWithHandler.addHandler "
    "records the key and keeps the handler) and handle(new NodeUsageEvent(owner, the case's item, the familiar)); "
    "Projectile.create(source, victim, id) records its fixed heights and delay with the distance-based speed as null. "
    "DesertWyrmNPC's, UnicornStallionNPC's, SmokeDevilNPC's and VoidTorcherNPC's configureFamiliar option handlers are driven "
    "through configureFamiliar (ClassScanner.definePlugin records the class and calls newInstance; NPCDefinition's "
    "getHandlers().put and setOptionHandler record the key and keep the handler) and handle(the owner or another player, the "
    "familiar, the option), with the submitted burrow pulse run; MiningNode is compiled unchanged (ServerConstants and "
    "Repository are compile-only stubs), Direction.get is spliced verbatim, and FamiliarManager.isOwner, the NPC's "
    "isMovementLocked, ContentAPI.isPoisoned, setInvisible and RegionManager.getObject (the case's declared tiles with an "
    "optional object id and name) are recording adapters. "
    "ForgeRegentNPC's and PyreLordNPC's firemake use-with handlers (ForgeRegentFiremake, PyreLordFiremake) are driven "
    "through configureFamiliar (definePlugin, newInstance's addHandler on the class's two NPC ids) and handle(new "
    "NodeUsageEvent(the owner or another player, the case's log, the familiar)) with the submitted pulse run; Log is "
    "compiled unchanged; the animation definition's getDurationTicks, the zone monitor's isInZone, Entity.moveStep and "
    "faceLocation, GroundItemManager's create (a ground item whose isActive answers from the case) and destroy, "
    "FireMakingPulse.getAsh (the ashes), SceneryBuilder.add, the diary's finishTask are recording adapters; "
    "Location.getRegionId and Scenery.getFaceLocation (a 1x1 node) are the original's formulas. "
    "DreadfowlNPC, IronTitanNPC and SteelTitanNPC are compiled unchanged and driven the same way, plus the familiar's own "
    "combat handler (Familiar.setCombatHandler keeps it): canSwing and swing(familiar, the case's target, a swing state); "
    "MeleeSwingHandler's canSwing and swing, the magic handler's canSwing (the case's InteractionType), MultiSwingHandler's "
    "swing, isAccurateImpact, calculateHit and getCurrent().getStyle(), SwitchAttack, the combat pulse's isAttacking and "
    "getNextAttack, Entity.inCombat and BattleState's setMaximumHit, setStyle and setTargets are recording adapters "
    "(world/dragonfire's MultiSwingHandler and the melee and magic handlers have their own corpora)."
    " BeaverNPC (Multichop with its two pulses and its startFollowing override), CompostMoundNPC (Generate Compost, its "
    "configureFamiliar with CompostBucketPlugin's newInstance and handle, driven through the configured handler and "
    "directly, and CompostMoundDialogue's open and handle) and HydraNPC (Regrowth) are driven the same "
    "way, every earlier class's special is also run on a scenery target, and the driver's follow operation calls "
    "startFollowing; Scenery (the case's id and name), FarmingPatch.forObject and getPatchFor, Patch.regrowIfTreeStump, "
    "CompostBins.forObject and getBinForPlayer, CompostBin's getters (the case's bin), addItem and close, "
    "Pathfinder.find(start, destination), the pulse manager's clear, Container.add(item, player), "
    "DialogueInterpreter.contains, FamiliarManager.getFamiliar, BurdenBeast.openInterface and the DialoguePlugin wrappers "
    "npc, player, options and end are recording adapters."
)


def fish_constants():
    """The Fish constants as `NAME(itemId, experience)`, from the pinned Fish.kt (an item id is its Items constant name's numeric suffix)."""
    text = read(SERVER / "content/global/skill/fishing/Fish.kt")
    out = []
    for name, item, experience in re.findall(r"^\s+([A-Z_]+)\(Items\.([A-Z_0-9]+), \d+, ([0-9.]+),", text, re.M):
        out.append(f"{name}({int(item.rsplit('_', 1)[1])}, {experience})")
    if len(out) < 30:
        raise RuntimeError("Fish.kt constants not found")
    return ",\n    ".join(out)


def gem_constants():
    text = read(SERVER / "content/global/skill/crafting/gem/Gems.java")
    out = [f"{name}({uncut})" for name, uncut in re.findall(r"^\s+([A-Z_]+)\(new Item\((\d+)\), new Item\(\d+\)", text, re.M)]
    if len(out) < 4:
        raise RuntimeError("Gems constants not found")
    return ",\n    ".join(out)


def splices():
    direction = read(SERVER / "core/game/world/map/Direction.java")
    weapon = read(SERVER / "core/game/node/entity/combat/equipment/WeaponInterface.java")
    location = read(SERVER / "core/game/world/map/Location.kt")
    styles = re.findall(r"public static final int STYLE_[A-Z_]+ = \d+;", weapon)
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* SKILL_NAME */": re.search(r"public static final String\[\] SKILL_NAME = \{[^}]*\};", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* STYLES */": "\n    ".join(styles),
        "/* ROLL_WEIGHTED_VARARGS */": c.method(read(SERVER / "core/tools/RandomFunction.java"), "public static Item rollWeightedChanceTable(WeightedChanceItem... table)"),
        "/* ROLL_WEIGHTED */": c.method(read(SERVER / "core/tools/RandomFunction.java"), "public static Item rollWeightedChanceTable(List<WeightedChanceItem> table)"),
        "/* EQUIPMENT_SLOTS */": re.search(r"public static final int SLOT_HAT = 0,[^;]*;", read(SERVER / "core/game/container/impl/EquipmentContainer.java")).group(),
        "/* LOGICAL_DIRECTION */": c.method(direction, "public static Direction getLogicalDirection(Location location, Location l)"),
        "/* DIRECTION_GET */": c.method(direction, "public static Direction get(int rotation)"),
        "/* FISH */": fish_constants(),
        "/* GEMS */": gem_constants(),
        "/* WINTER_STORAGE_ITEM */": re.search(r"WINTER_STORAGE_SCROLL\(\d+, (\d+),", read(SERVER / "content/global/skill/summoning/SummoningScroll.java")).group(1),
        "/* GET_DISTANCE */": "/* " + c.method(location, "@JvmStatic fun getDistance(first: Location, second: Location): Double {") + " */",
    }


def generate(check):
    lock = json.loads(read(ROOT / "upstream.lock.json"))
    path = ROOT / "reference" / "server"
    if run(["git", "-C", path, "rev-parse", "HEAD"]).stdout.decode().strip() != lock["server"]["commit"]:
        raise RuntimeError("Reference pin differs")
    run(["git", "-C", path, "diff", "--quiet", "HEAD", "--"])
    RUN.mkdir(parents=True, exist_ok=True)
    classes = RUN / "classes"
    if classes.exists():
        shutil.rmtree(classes)
    classes.mkdir()
    summoning.RUN = RUN
    simple = summoning.artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                                sorted((ROOT / "runs").glob("*-oracle/json-simple-1.1.1.jar")))
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = summoning.artifact(constants, "ConstLib-1.4.28.jar", sorted((ROOT / "runs").glob("*-oracle/ConstLib-1.4.28.jar")))
    jars = c.artifacts()
    std = next(p for p in jars if p.name.startswith("kotlin-stdlib-"))
    java, kotlin = [], []
    for name in UNMODIFIED:
        read(SERVER / name)
        (java if name.endswith(".java") else kotlin).append(SERVER / name)
    for name in OBSERVED:
        read(SERVER / name)
    spliced = splices()
    staged = RUN / "adapters"
    if staged.exists():
        shutil.rmtree(staged)
    for source in sorted(p for p in (HERE / "adapters").rglob("*") if p.suffix in (".java", ".kt")):
        text = read(source)
        for token, value in spliced.items():
            text = text.replace(token, value)
        if re.search(r"/\* [A-Z_]+ \*/", text):
            raise RuntimeError(f"Unfilled marker in {source}")
        target = staged / source.relative_to(HERE / "adapters")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")
        (java if target.suffix == ".java" else kotlin).append(target)
    cp = os.pathsep.join(map(str, [classes, std, simple, consts]))
    # Kotlin first (it reads the Java sources for their symbols), then javac against its classes.
    run(["java", "-Xmx1g", "-cp", os.pathsep.join(map(str, jars)), "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler", "-no-stdlib",
         "-no-reflect", "-nowarn", "-jvm-target", "11", "-classpath", os.pathsep.join(map(str, [std, simple, consts])), "-d", classes,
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
    read(ROOT / "oracle/summoning/generate.py")
    provenance = dict(format=1, upstream=dict(server=lock["server"]), sources=dict(sorted(c.SOURCES.items())), caseCount=len(cases),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), sourceHashAlgorithm="sha256, CR removed", kotlinCompiler="1.8.20", jvmFlags=JVM_FLAGS,
                      constants=dict(version=constants["version"], sha256=constants["sha256"]), kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/familiar-specials"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("familiar-specials fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original familiar special cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original familiar special cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
