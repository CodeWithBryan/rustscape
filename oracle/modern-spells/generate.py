"""Unmodified standard-book spell listeners (ModernListeners, SpellListener, SpellListeners, HomeTeleportHelper) over a recording world.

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
RUN = ROOT / "runs/modern-spells-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/skill/magic/modern/ModernListeners.kt",
    "content/global/skill/magic/modern/ModernData.kt",
    "content/global/skill/magic/spellconsts/Modern.kt",
    "content/global/skill/magic/SpellListener.kt",
    "content/global/skill/magic/SpellListeners.kt",
    "content/global/skill/magic/SpellUtils.kt",
    "content/global/skill/magic/HomeTeleportHelper.kt",
    "content/global/skill/magic/TeleportMethod.kt",
    "core/game/node/entity/combat/spell/Runes.java",
    "core/game/node/entity/combat/spell/CombinationRune.java",
    "core/game/node/entity/combat/spell/MagicStaff.java",
    "core/game/world/map/zone/ZoneRestriction.java",
    "content/global/skill/prayer/Bones.kt",
    "content/global/skill/smithing/smelting/Bar.java",
    "content/data/Quests.kt",
    "core/game/node/entity/combat/spell/MagicSpell.java",
    "content/minigame/mta/EnchantSpell.kt",
    "content/global/skill/magic/modern/EnchantCrossbowSpell.java",
    "content/global/handlers/iface/BoltEnchantingInterface.java",
    "content/global/skill/magic/modern/ChargeSpell.java",
    "content/global/skill/magic/modern/SpellCharge.kt",
    "content/minigame/mta/TelekineticGrabSpell.java",
    "content/minigame/bountyhunter/BountyLocateSpell.java",
    "content/global/skill/magic/ancient/AncientTeleportPlugin.java",
    "content/global/skill/magic/modern/TeleotherSpells.java",
    "content/global/skill/magic/SpellTablets.kt",
    "content/global/skill/magic/lunar/LunarListeners.kt",
    "content/global/skill/magic/lunar/LunarData.kt",
    "content/global/skill/magic/spellconsts/Lunar.kt",
    "content/global/skill/magic/lunar/MagicImbueSpell.java",
    "content/global/skill/magic/lunar/VengeanceSpell.java",
    "content/global/skill/magic/lunar/HealSpell.java",
    "content/global/skill/magic/lunar/StatBoostSpell.java",
    "content/global/skill/magic/lunar/StatRestoreSpell.java",
    "content/global/skill/cooking/CookableItems.java",
    "content/global/skill/magic/MagicAltarListener.kt",
    "content/global/handlers/iface/NPCContactInterface.kt",
    "content/global/skill/magic/SpellbookSwapDialogue.java",
    "content/minigame/mta/MTAListeners.kt",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/api/EquipmentSlot.kt",
    "core/game/event/Events.kt",
    "core/game/interaction/Script.kt",
    "core/game/interaction/ScriptProcessor.kt",
    "core/game/interaction/MovementPulse.java",
    "core/game/node/Node.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/item/Item.java",
    "core/game/container/Container.java",
    "core/game/world/map/Location.kt",
    "core/game/node/entity/player/link/TeleportManager.java",
    "core/game/node/entity/player/link/SpellBookManager.java",
    "core/game/node/entity/player/link/diary/AchievementDiary.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/ServerConstants.kt",
    "content/global/skill/smithing/smelting/SmeltingPulse.java",
    "content/region/kandarin/ardougne/quest/plaguecity/PlagueCityListeners.kt",
    "content/minigame/mta/impl/GraveyardZone.java",
    "content/global/handlers/iface/tabs/MagicTabInterface.kt",
    "core/net/packet/PacketProcessor.kt",
    "core/game/node/entity/player/link/SpellBookManager.java",
    "core/game/node/entity/combat/spell/SpellBlocks.java",
    "core/game/node/entity/combat/CombatSwingHandler.kt",
    "core/game/node/entity/impl/Projectile.java",
    "core/game/node/item/GroundItem.java",
    "core/game/node/item/GroundItemManager.java",
    "core/game/interaction/SpecialGroundItems.java",
    "core/game/global/action/PickupHandler.kt",
    "core/game/system/timer/PersistTimer.kt",
    "core/tools/RandomFunction.java",
    "content/minigame/mta/impl/EnchantingZone.java",
    "content/minigame/mta/impl/AlchemistZone.java",
    "core/game/world/map/Direction.java",
    "content/minigame/mta/impl/TelekineticZone.java",
    "content/minigame/mta/MageTrainingArenaPlugin.java",
    "content/minigame/bountyhunter/BountyHunterActivity.java",
    "content/minigame/bountyhunter/BountyEntry.java",
    "content/global/skill/farming/Patch.kt",
    "content/global/skill/farming/FarmingPatch.kt",
    "content/global/skill/farming/CompostBins.kt",
    "content/data/consumables/Consumables.java",
    "core/game/consumable/Potion.java",
    "core/game/system/timer/impl/SkillRestore.kt",
    "core/game/system/timer/impl/SpellbookSwap.kt",
    "core/game/world/map/RegionManager.kt",
    "core/api/Commands.kt",
    "content/global/handlers/iface/TeleotherInterface.kt",
    "content/region/kandarin/yanille/quest/thehandinthesand/dialogue/BertDialogue.kt",
    "content/region/kandarin/yanille/quest/thehandinthesand/quest/TheHandintheSand.kt",
    "core/game/interaction/InterfaceListener.kt",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/dialogue/DialoguePlugin.java",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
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


def splices():
    plague = read(SERVER / "content/region/kandarin/ardougne/quest/plaguecity/PlagueCityListeners.kt")
    bert = read(SERVER / "content/region/kandarin/yanille/quest/thehandinthesand/dialogue/BertDialogue.kt")
    sand = read(SERVER / "content/region/kandarin/yanille/quest/thehandinthesand/quest/TheHandintheSand.kt")
    contact = bert[bert.index("class BertNPCContactDialogueFile"):]
    return {
        "/* BERT_POST_QUEST */": re.search(r"const val ATTRIBUTE_BERT_POST_QUEST = \"[^\"]*\"", sand).group(),
        "/* BERT_CAN_CONTACT */": re.search(r"fun canContact\(player: Player\): Boolean \{[^}]*\}", contact).group(),
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* ARDOUGNE_TELE_ATTRIBUTE */": re.search(r"const val ARDOUGNE_TELE_ATTRIBUTE = \"[^\"]*\"", plague).group(),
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
    folder = ROOT / "fixtures/modern-spells"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Standard-book spell listener fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original standard-book spell listener cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original standard-book spell listener cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
