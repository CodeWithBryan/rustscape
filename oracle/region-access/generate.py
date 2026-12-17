"""The region access handlers (entrances, gates and their NPCs) over a recording world.

Every class named in UNMODIFIED is compiled unchanged. Java/Kotlin are the test oracle only. --check never rewrites the
fixture.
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
RUN = ROOT / "runs/region-access-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/asgarnia/taverley/handlers/TaverlyDungeonPlugin.java",
    "content/region/asgarnia/taverley/handlers/ArmourSuitNPC.java",
    "core/game/system/task/Pulse.java",
    "content/region/kandarin/gnomestronghold/handlers/GnomeStrongholdPlugin.java",
    "content/region/kandarin/gnomestronghold/handlers/GnomeStrongholdLadderListener.kt",
    "content/region/wilderness/handlers/WildernessDitchPlugin.java",
    "content/region/wilderness/handlers/WildernessInterfacePlugin.java",
    "content/region/misc/keldagrim/handlers/KeldagrimPlugin.kt",
    "content/region/desert/handlers/ShantayPassPlugin.java",
    "content/region/desert/handlers/ShantayOptionPlugin.java",
    "content/region/desert/dialogue/ShantayDialogue.java",
    "content/region/desert/dialogue/ShantayGuard.java",
    "content/region/misc/keldagrim/handlers/KeldagrimListeners.kt",
    "content/region/misc/keldagrim/handlers/KeldagrimCartMethods.kt",
    "core/game/dialogue/FacialExpression.java",
    "core/tools/TickUtils.kt",
    "core/api/Container.kt",
    "content/region/desert/dialogue/RugMerchantDialogue.java",
    "core/tools/Globals.kt",
    "content/region/misc/keldagrim/dialogue/CartConductorDialogue.kt",
    "content/region/misc/keldagrim/dialogue/DwarvenBoatmanDialogue.kt",
    "core/api/DialUtils.kt",
    "core/game/dialogue/DialogueTopic.kt",
    "core/tools/DialogueConst.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/game/interaction/PluginInteraction.java",
    "core/game/interaction/PluginInteractionManager.java",
    "core/game/interaction/MovementPulse.java",
    "core/game/interaction/DestinationFlag.java",
    "core/game/global/action/ClimbActionHandler.java",
    "core/game/node/entity/lock/ActionLocks.java",
    "core/game/node/entity/impl/PulseManager.java",
    "core/game/node/entity/impl/PulseType.java",
    "core/plugin/ClassScanner.kt",
    "core/game/component/Component.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/node/entity/player/link/InterfaceManager.java",
    "core/game/world/map/Location.kt",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/node/item/Item.java",
    "content/minigame/blastfurnace/BlastFurnace.kt",
    "core/game/node/entity/impl/Properties.java",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/IntType.kt",
    "content/data/Quests.kt",
    "core/game/node/entity/player/link/appearance/Appearance.java",
    "core/game/node/entity/impl/WalkingQueue.java",
    "core/cache/def/impl/NPCDefinition.java",
    "core/game/container/Container.java",
    "core/game/container/impl/BankContainer.java",
    "core/game/global/action/DoorActionHandler.java",
    "core/api/ContentAPI.kt",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/node/Node.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/impl/Properties.java",
    "core/game/node/entity/combat/CombatPulse.kt",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/player/link/PacketDispatch.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/map/RegionManager.kt",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "core/game/node/entity/skill/Skills.java",
    "content/global/skill/agility/AgilityHandler.java",
    "core/game/node/entity/impl/ForceMovement.java",
    "core/game/world/map/Direction.java",
    "core/game/world/map/path/Pathfinder.java",
    "core/game/world/map/path/Path.java",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/world/repository/Repository.kt",
    "core/game/container/impl/EquipmentContainer.java",
    "core/game/node/entity/combat/ImpactHandler.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged TaverlyDungeonPlugin (the suits-of-armour gate 2143/2144), ArmourSuitNPC (453) and "
    "GnomeStrongholdPlugin (main gate 190, tree doors 1967/1968, rocks 9316/9317) with the core's Pulse, compiled with Kotlin 1.8.20/JDK 11 against ConstLib 1.4.28. SceneryDefinition's handler map, "
    "AbstractNPC's id mapping (its constructors, newInstance and forId are the original's bodies), NPC.create's body, "
    "NPC's init, clear, setRespawn, setWalks, isActive and inCombat, the combat pulse's attack and isAttacking, "
    "Properties.getSpawnLocation, the world pulser's submit, ContentAPI handleAutowalkDoor, RegionManager.getObject, "
    "SceneryBuilder's replace, remove and add (which write the case's declared objects), Scenery's constructors and "
    "Player's location, attributes, messages and Skills.hasLevel, ForceMovement.run, AgilityHandler.walk, "
    "Pathfinder.find with Path.walk, SceneryBuilder's timed replace/add and Scenery's charge are recording adapters whose answers come from declared case state; "
    "they are service inputs, not ports. The driver registers each class as ClassScanner does, calls handle with a "
    "scenery of the id, tile and rotation an operation names and the player where it says, runs a submitted pulse's "
    "body by its index, clears an NPC (the death path's clear) and deactivates one. The static ARMOUR_SUITS are reset "
    "before every case. No option dispatch, door walk, NPC spawn, combat, pulse scheduling (Pulse.update's delay and "
    "node checks), forced movement, path walking or scenery change in a world is established by this corpus. "
    "GnomeStrongholdLadderListener (PluginInteraction for ladders 1747/1746) is driven through its handle(player, node) "
    "with PluginInteraction, PluginInteractionManager.register, MovementPulse's constructor (it records the destination "
    "override's answer), PulseManager.run, ActionLocks, faceLocation and ClimbActionHandler.climb as recording "
    "adapters; the driver runs the movement pulse's pulse() by its index (no walk to the approach tile is established). "
    "WildernessDitchPlugin (23271 \"cross\") and WildernessInterfacePlugin (component 382, defined through "
    "ClassScanner.definePlugin) are driven through handle, the movement pulse's pulse() and the component's handle "
    "with ComponentDefinition.put, InterfaceManager.close, PulseManager.run with its PulseType, playAudio and "
    "Location.getDistance as adapters; the scenery attributes wildy_ditch and wildy_gate are declared by an attribute "
    "op where content outside this corpus would set them. handleBotDitch (bots) is not driven. KeldagrimPlugin.kt is "
    "compiled unchanged; KeldagrimOptionHandlers is driven (its handle by option and id, with "
    "Properties.setTeleportLocation and DialogueInterpreter.open recorded), and GETrapdoorDialogue as the interpreter "
    "does (getIds, newInstance(player), open, handle(0, button), the stage after each; options through the "
    "interpreter's recorded sendOptions); BlastFurnaceDoorDialogue compiles against shape-only adapters and is not "
    "driven. KeldagrimListeners and KeldagrimCartMethods (with TravelToKeldagrimPulse and TravelFromKeldagrimPulse) "
    "are compiled unchanged: InteractionListener.on is a recording adapter keeping the handler (invoked with the "
    "player and a scenery), hasRequirement is recorded with the quest's name and answered by the case's requirement "
    "flag (QuestReq is not covered), and NPC(id) with its location, direction, init and clear, Appearance.rideCart, "
    "WalkingQueue.reset and addPath and InterfaceManager.open/close(Component) are recording adapters; each pulse's "
    "body is run by index tick by tick (no walk, fade, cart animation or NPC spawn in a world is established). "
    "ShantayPassPlugin (with its ShantayComponentPlugin on 565) and ShantayOptionPlugin are compiled unchanged and "
    "driven through handle (a scenery, or an NPC for the NPC option keys: npcHandle), getDestination and the "
    "component's handle, with NPCDefinition's handler map, ComponentDefinition.forId().setPlugin, the inventory over "
    "the case's declared items, the bank's open, DialogueInterpreter's open, sendDialogue, sendDialogues (recorded at "
    "the overload every other reaches) and sendItemMessage, InterfaceManager.open, and ContentAPI's handleDoor, "
    "sendMessage, sendNPCDialogue (whole messages: splitLines is not covered) and forceMove as recording adapters; "
    "inInventory and removeItem keep their bodies for the inventory. The dialogues they open, ShantayDialogue (836) and "
    "ShantayGuard (837, 838), are compiled unchanged and driven as the interpreter does: the prototype's getIds, "
    "newInstance(player) and open(args) (an NPC, null, true or none), then handle(0, button) per step, with the "
    "stage after each; DialoguePlugin's end and close, player(...) (through the interpreter), sendOptions, "
    "NPC.openShop, Player.lock/unlock, Repository.findNPC (the case's \"found\" ids) and the world pulser's submit "
    "are recording adapters, and the submitted jail and walk pulses' bodies are run by index with the player where "
    "the operation says. RugMerchantDialogue (2291-2294, 2296, 2298, 3020) is compiled unchanged with Globals.kt "
    "(colorize) and driven through ClassScanner's dialogue branch (init: DialogueInterpreter.add recorded, the "
    "RugMerchantPlugin it defines kept and driven by npcHandle), the interpreter's open and handle as above, the carpet "
    "pulse's pulse() tick by tick with the player where the operation says, its stop() and the logout listener it "
    "registers; DialoguePlugin's init and npc(..) keep their bodies, and ContentAPI's setVarp, playJingle, "
    "registerLogoutListener, clearLogoutListener and removeItem (the equipment over the case's declared slots), "
    "GameWorld.getTicks (the case's ticks), ImpactHandler.setDisabledTicks, InterfaceManager.removeTabs/restoreTabs, "
    "EquipmentContainer's get, replace and remove, PacketDispatch.sendInterfaceConfig, Entity.animate, "
    "Player.moveStep and AgilityHandler.walk's infiniteRun overload are recording adapters (no flight, walk, tab or "
    "appearance change in a world is established). CartConductorDialogue (2180-2182) is compiled unchanged and driven "
    "the same way (getIds, open with an NPC, null or none, handle); its purchaseTrip and Keldagrim options reach "
    "KeldagrimCartMethods as above, whose pulses run by index. DwarvenBoatmanDialogue.kt (the Forth and Back dialogues, 2205 and 2206, with TravelForthPulse and TravelBackPulse) is compiled unchanged with DialUtils.kt (splitLines), DialogueTopic.kt and DialogueConst.kt and driven through DialoguePlugin's own open (its body: the active topics cleared, the NPC argument, then the interpreter's handle(0, 0)) and a choose op that runs the interpreter's handle(componentId, buttonId) with the original's body for a plugin without a file (the END_DIALOGUE close, a topic by buttonId - 2 with the player's line and its stage, else the plugin's handle(.., buttonId - 1); the chatbox-buttonid attribute and the selection event are not covered); npcl, playerl, player(expression, ..) and showTopics keep their bodies, and ContentAPI's getAttribute/setAttribute (GameAttributes' \"/save:\" read stripped), setComponentVisibility, sendDialogueOptions, submitWorldPulse, lock, unlock, openInterface, closeInterface and teleport (INSTANT), with Player.getUsername (the case's \"username\"), are recording adapters; each pulse's body is run by index tick by tick (no fade, lock or teleport in a world is established). Registrations are grouped by kind (scenery keys, NPC option keys, the rest), "
    "each in registration order."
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
                      [ROOT / "runs/slayer-entrances-oracle/json-simple-1.1.1.jar", ROOT / "runs/entrana-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/slayer-entrances-oracle/ConstLib-1.4.28.jar", ROOT / "runs/entrana-oracle/ConstLib-1.4.28.jar"])
    java, kotlin = [], []
    for name in UNMODIFIED:
        path = SERVER / name
        read(path)
        (java if name.endswith(".java") else kotlin).append(path)
    for name in OBSERVED:
        read(SERVER / name)
    spliced = {}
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
    version = next(line for line in run(["java", "-version"]).stderr.decode().splitlines() if " version " in line)
    provenance = dict(format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(cases),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), sourceHashAlgorithm="sha256, CR removed",
                      kotlinCompiler="1.8.20", javaVersion=version, jvmFlags=JVM_FLAGS,
                      constants=dict(version=constants["version"], sha256=constants["sha256"]),
                      kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/region-access"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Region access fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original region access cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original region access cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
