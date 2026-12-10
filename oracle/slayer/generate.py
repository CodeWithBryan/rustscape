"""Unmodified slayer sources (SlayerFlags, SlayerManager, SlayerUtils, Master, Tasks) over a recording world.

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
RUN = ROOT / "runs/slayer-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/skill/slayer/SlayerFlags.kt",
    "content/global/skill/slayer/SlayerManager.kt",
    "content/global/skill/slayer/SlayerUtils.kt",
    "content/global/skill/slayer/Master.java",
    "content/global/skill/slayer/Tasks.java",
    "content/data/Quests.kt",
    "core/game/event/Event.kt",
    "core/game/event/EventHook.kt",
    "core/api/LoginListener.kt",
    "core/api/PersistPlayer.kt",
    "core/api/ContentInterface.kt",
    "core/api/EquipmentSlot.kt",
    "content/global/skill/slayer/SlayerEquipmentFlags.kt",
    "content/global/skill/slayer/BansheeNPC.java",
    "content/global/skill/slayer/GargoyleNPC.java",
    "content/global/skill/slayer/KuraskNPC.java",
    "content/global/skill/slayer/DesertLizardPlugin.java",
    "content/global/skill/slayer/RockSlug.kt",
    "content/global/skill/slayer/TurothBehavior.kt",
    "content/global/skill/slayer/SlayerRewardPlugin.java",
    "content/global/skill/slayer/AberrantSpectreNPC.java",
    "content/global/skill/slayer/BasiliskNPC.java",
    "content/global/skill/slayer/CockatriceNPC.java",
    "content/global/skill/slayer/MirrorShieldHandler.java",
    "content/global/skill/slayer/BugSwarmNPC.java",
    "content/global/skill/slayer/CaveHorrorNPC.java",
    "content/global/skill/slayer/DustDevilNPC.java",
    "content/global/skill/slayer/BuglanternPlugin.java",
    "content/global/skill/slayer/AbyssalDemonNPC.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/api/Event.kt",
    "core/game/event/Events.kt",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/entity/impl/Properties.java",
    "core/game/node/entity/player/link/SpellBookManager.java",
    "core/game/node/entity/player/link/diary/AchievementDiaryManager.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/game/node/entity/combat/BattleState.java",
    "core/cache/def/impl/NPCDefinition.java",
    "core/tools/RandomFunction.java",
    "content/global/handlers/item/equipment/fistofguthixgloves/FOGGlovesManager.kt",
    "content/global/skill/skillcapeperks/SkillcapePerks.kt",
    "core/game/node/Node.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/item/Item.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/npc/NPCBehavior.kt",
    "core/game/node/entity/combat/ImpactHandler.java",
    "core/game/node/entity/combat/InteractionType.java",
    "core/game/node/entity/combat/CombatSwingHandler.kt",
    "core/game/node/entity/combat/MeleeSwingHandler.kt",
    "core/game/node/entity/combat/MagicSwingHandler.kt",
    "core/game/node/entity/combat/CombatStyle.java",
    "core/game/node/entity/combat/CombatPulse.kt",
    "core/game/node/entity/impl/Animator.java",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/world/map/Location.kt",
    "core/game/world/GameWorld.kt",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "core/plugin/ClassScanner.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/game/interaction/IntType.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/component/Component.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/interaction/OptionHandler.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/game/node/entity/player/link/InterfaceManager.java",
    "core/game/node/entity/player/link/quest/QuestRepository.java",
    "core/game/container/Container.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged SlayerFlags, SlayerManager, SlayerUtils, Master, Tasks, Quests, Event, EventHook, "
    "LoginListener, PersistPlayer and ContentInterface, compiled with Kotlin 1.8.20/JDK 11 against the pinned ConstLib "
    "1.4.28 and json-simple 1.1.1 artifacts. RandomFunction.random(int) and random(int, int) and the Skills constants are "
    "pinned text spliced into adapter shells; RandomFunction.RANDOM returns the case's declared draws (so the shuffle of "
    "SlayerUtils.generate is Collections.shuffle over those draws). Player (skills, combat level, diary finishTask, "
    "sendMessage(s), hook, spell book), the attribute map (getAttribute/setAttribute), setVarp, inEquipment, rewardXP, "
    "hasRequirement(player, quest, false), NPCDefinition.getName, the killed NPC's maximum lifepoints, "
    "FOGGlovesManager.updateCharges and the BattleState weapon/ammunition/spell are recording adapters whose results come "
    "from declared case state; they are service inputs, not ports. Covered: the Tasks and Master tables, Tasks.forId and "
    "Master.forId, every SlayerFlags member, the manager's login, savePlayer (its text, in JSON-simple's HashMap order), "
    "parsePlayer (legacy and flag keys, the failures of a malformed file), the NPCKilled hook (experience, dragon gloves, "
    "the task count, streaks, points and every completion message), generate/assign/canBeAssigned, hasRequirements, "
    "hasSameTask, pluralise and hasBroadWeaponEquipped. Also complete and unchanged: SlayerEquipmentFlags, BansheeNPC, "
    "GargoyleNPC, KuraskNPC, DesertLizardPlugin, RockSlug, TurothBehavior and EquipmentSlot, over recording stand-ins for "
    "AbstractNPC (its super checkImpact/onImpact/newInstance), NPCBehavior, the melee and magic swing handlers, the "
    "battle state (its neutralizeHits spliced verbatim), the impact handler, the combat pulse, locks, walking queue, "
    "skills, inventory, attributes, forceWalk, SkillcapePerks, UseWithHandler and InteractionListener registration. "
    "Covered there: the equipment flags of every head-slot branch with the icon, shield and cape perk, every has*, "
    "getDamAccBonus and isSlayerEq; the classes' bodies over declared hits, lifepoints, draws, ticks and weapons. "
    "Also complete and unchanged: SlayerRewardPlugin with SlayerMasterPlugin, SlayerHelmCraftPlugin and the helm's "
    "disassemble handler, over recording stand-ins for ComponentDefinition.setPlugin, the definitions' handler maps, "
    "ClassScanner.definePlugin(s), InterfaceManager.open/getOpened (open runs the component's registered plugin), the "
    "packet dispatch's sendString/sendInterfaceConfig, the inventory (freeSlots, add with and without the player, remove, "
    "containItems), addExperience, lock, isAdmin and the quest points. Covered there: the registrations, every button "
    "of the three tabs over points, opened tabs, tasks, blocked lists, quest points, admins and unlocks, the point text's "
    "padding, the masters' rewards option with and without Smoking Kills, the helm's craft and disassemble. "
    "Also complete and unchanged: AberrantSpectreNPC, BasiliskNPC, CockatriceNPC, MirrorShieldHandler, BugSwarmNPC, "
    "CaveHorrorNPC, DustDevilNPC, BuglanternPlugin and AbyssalDemonNPC, over a recording MagicSwingHandler, the equipment's "
    "containsItem, decrementPrayerPoints, the inventory's replace, the combat pulse's setHandler, a recording "
    "MeleeSwingHandler.swing, Entity.getLocation/graphics/teleport(location, ticks) and getPathableRandomLocalCoordinate "
    "(recorded; it answers the centre moved east by the radius). Covered there: getIds, the abyssal demon's swing over "
    "player, NPC and no victims and every draw of its teleport, the shared "
    "mirror handler, each checkImpact and handler impact/isAttackable for every protection over player, NPC and no "
    "attackers, the cave horror's draws and lifepoints, the lanterns in the equipment, the lantern's registration, "
    "lighting and extinguishing. "
    "Not covered: the dialogue, the live world, diaries, quests, experience, varps, the equipment and the super "
    "bodies, which are recorded calls here."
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
    random = read(SERVER / "core/tools/RandomFunction.java")
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* RANDOM_MAX */": c.method(random, "public static final int random(int maxValue)"),
        "/* RANDOM_BETWEEN */": c.method(random, "public static final int random(int a, int b)"),
        "/* NEUTRALIZE */": c.method(read(SERVER / "core/game/node/entity/combat/BattleState.java"), "public void neutralizeHits()"),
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
    folder = ROOT / "fixtures/slayer"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Slayer fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original slayer cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original slayer cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
