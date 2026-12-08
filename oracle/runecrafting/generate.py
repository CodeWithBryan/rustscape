"""Unmodified runecrafting sources (RunecraftingPlugin, EssenceTeleport, RunecraftingData, Rune, RuneCraftPulse, ...) over a recording world.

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
RUN = ROOT / "runs/runecrafting-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/travel/EssenceTeleport.kt",
    "content/global/skill/runecrafting/RunecraftingPlugin.java",
    "content/global/skill/runecrafting/RunecraftingData.kt",
    "content/global/skill/runecrafting/Rune.java",
    "content/global/skill/runecrafting/RuneCraftPulse.java",
    "content/global/skill/runecrafting/CombinationRune.java",
    "content/global/skill/runecrafting/CombinationRunePlugin.java",
    "content/global/skill/runecrafting/MysteriousRuinListener.kt",
    "content/global/skill/runecrafting/RunePouchPlugin.kt",
    "content/global/skill/runecrafting/TalismanEnchantingListener.kt",
    "content/global/skill/runecrafting/PouchManager.kt",
    "content/global/skill/runecrafting/abyss/AbyssPlugin.kt",
    "content/global/skill/runecrafting/abyss/AbyssalNPC.java",
    "core/tools/Globals.kt",
    "content/global/skill/magic/TeleportMethod.kt",
    "core/game/node/entity/combat/spell/Runes.java",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/game/system/task/Pulse.java",
    "core/game/system/command/sets/StatAttributeKeys.kt",
    "core/api/Container.kt",
    "core/api/EquipmentSlot.kt",
    "core/game/interaction/IntType.kt",
    "content/data/Quests.kt",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/event/Events.kt",
    "core/game/interaction/OptionHandler.java",
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/Script.kt",
    "core/game/dialogue/DialogueAction.java",
    "core/plugin/Plugin.java",
    "core/plugin/ClassScanner.kt",
    "core/plugin/Initializable.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/cache/def/impl/NPCDefinition.java",
    "core/cache/def/impl/ItemDefinition.java",
    "core/game/node/entity/impl/Projectile.java",
    "core/game/node/entity/impl/Animator.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/player/link/TeleportManager.java",
    "core/game/node/entity/player/link/GlobalData.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/game/node/entity/player/info/Rights.java",
    "core/game/node/entity/player/link/quest/QuestRepository.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/update/flag/context/Animation.java",
    "core/game/world/update/flag/context/Graphics.java",
    "core/game/global/action/ClimbActionHandler.java",
    "core/game/container/impl/EquipmentContainer.java",
    "core/ServerConstants.kt",
    "core/tools/RandomFunction.java",
    "core/game/container/Container.java",
    "content/global/skill/runecrafting/RunePouch.java",
    "content/global/skill/runecrafting/abyss/DarkMageDialogue.java",
    "content/global/skill/runecrafting/abyss/ZamorakMageDialogue.java",
    "content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt",
    "core/game/world/map/Location.kt",
    "core/game/world/map/RegionManager.kt",
    "core/game/system/timer/impl/Skulled.kt",
    "core/game/node/entity/npc/AbstractNPC.java",
    "content/global/handlers/item/equipment/fistofguthixgloves/FOGGlovesManager.kt",
    "content/minigame/greatorbproject/OrbProjUtils.kt",
    "content/region/asgarnia/falador/diary/FaladorAchievementDiary.kt",
    "content/region/karamja/diary/KaramjaAchievementDiary.kt",
    "content/region/misthalin/lumbridge/diary/LumbridgeAchivementDiary.kt",
    "content/region/misthalin/varrock/diary/VarrockAchivementDiary.kt",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged EssenceTeleport, RunecraftingPlugin, RunecraftingData (Staff, Tiara, Talisman, MysteriousRuins, "
    "Altar), Rune, RuneCraftPulse, CombinationRune, CombinationRunePlugin, MysteriousRuinListener, TalismanEnchantingListener, RunePouchPlugin, PouchManager, "
    "TeleportMethod, Runes, SkillPulse, Pulse, StatAttributeKeys, Container, EquipmentSlot, IntType and Quests, compiled "
    "with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 artifact. RandomFunction's random members, the Skills "
    "constants, the Great Orb Project altars and the diary task constants are pinned text spliced into adapter shells; "
    "RandomFunction.RANDOM and Math.random return the case's declared draws. The player (location, quest repository, "
    "rights, inventory, saved global data, interfaces, pulse manager, equipment, attributes, diaries), the NPC, items, "
    "scenery, definitions' handler maps, ClassScanner.definePlugin, UseWithHandler.addHandler, the InteractionListener "
    "registrations, Projectile, the world pulser, ClimbActionHandler, the minimap packet, TeleportEvent dispatch and "
    "every ContentAPI member the content calls are recording adapters whose answers come from declared case state; "
    "they are service inputs, not ports. The pouches' Container is an adapter modelling the original's add, remove, contains, getAmount, freeSlots, get, shift, isEmpty and toArray for non-stackable items (a service input; the real class is pinned by inventory-oracle). The driver calls the registered "
    "plugin's handle, EssenceTeleport's teleport and home, the submitted world pulses' bodies (pulse()), "
    "RuneCraftPulse's Pulse.update(), CombinationRunePlugin.handle, RuneCraftPulse.getMultiplier, and the "
    "MysteriousRuinListener and TalismanEnchantingListener handlers, their queued scripts and dialogue actions, RunePouchPlugin's handle and PouchManager's repair, parse and save, directly; no pulse runner, option dispatch, "
    "movement, interface, projectile, audio, teleport, inventory or quest behaviour is established by this corpus."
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
    orb = read(SERVER / "content/minigame/greatorbproject/OrbProjUtils.kt")
    out = {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* RANDOM_MAX */": c.method(random, "public static final int random(int maxValue)"),
        "/* RANDOM_RANGE */": c.method(random, "public static final int random(int a, int b)"),
        "/* RANDOM_DOUBLE */": c.method(random, "public static final double random(double a, double b)"),
        "/* ORB_ALTARS */": re.search(r"arrayOf\(\s*Altar\.[^)]*\)", orb).group(),
        "/* RUNE_POUCHES */": re.search(r"SMALL\(new Item\(5509\)[^;]*;", read(SERVER / "content/global/skill/runecrafting/RunePouch.java")).group(),
        "/* MED_POUCH_ATTR */": re.search(r'const val medPouchObtainedAttr = "[^"]*"',
                                          read(SERVER / "content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt")).group(),
    }
    return out


def constant(match):
    """`/* CONST:<path>:<NAME> */`: the value of `const val NAME = <int>` in the pinned file."""
    path, name = match.group(1), match.group(2)
    return re.search(r"const val " + name + r" = (\d+)", read(SERVER / path)).group(1)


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
                      [ROOT / "runs/thieving-stalls-oracle/json-simple-1.1.1.jar", ROOT / "runs/gathering-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/thieving-stalls-oracle/ConstLib-1.4.28.jar", ROOT / "runs/gathering-oracle/ConstLib-1.4.28.jar"])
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
        text = re.sub(r"/\* CONST:([^:]+):(\w+) \*/", constant, text)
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
    folder = ROOT / "fixtures/runecrafting"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Runecrafting fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original runecrafting cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original runecrafting cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
