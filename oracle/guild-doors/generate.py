"""The guild doors' original option handlers and ChampionsGuildDoor over a recording world.

MiningGuildPlugin, ChefGuildDoorPlugin and ChampionsGuildDoor are compiled unchanged. FishingGuild,
WizardGuildPlugin, WarriorsGuild, RangingGuildPlugin and HeroGuildPlugin are large classes whose other members
(dialogues, interfaces, NPCs, a use-with handler) are not this port: their `handle` (and RangingGuildPlugin's
`getDestination`, WarriorsGuild's `canEnter`) and their `newInstance`'s scenery handler lines are inserted verbatim
from the pinned source into a shell of the same class name. Java/Kotlin are the test oracle only. --check never
rewrites the fixture.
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
RUN = ROOT / "runs/guild-doors-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/asgarnia/falador/handlers/MiningGuildPlugin.java",
    "content/region/misthalin/varrock/handlers/ChefGuildDoorPlugin.java",
    "content/region/misthalin/varrock/handlers/ChampionsGuildDoor.kt",
]
# Classes whose door members are inserted into a shell: the source, then the methods taken verbatim.
SPLICED = {
    "content/region/kandarin/guilds/FishingGuild.java": [
        "public boolean handle(Player player, Node node, String option)",
    ],
    "content/region/kandarin/guilds/WizardGuildPlugin.java": [
        "public boolean handle(Player player, Node node, String option)",
    ],
    "content/region/asgarnia/burthorpe/handlers/wguild/WarriorsGuild.java": [
        "public boolean handle(Player player, Node node, String option)",
        "private boolean canEnter(final Player player)",
    ],
    "content/region/kandarin/seers/handlers/RangingGuildPlugin.java": [
        "public boolean handle(Player player, Node node, String option)",
        "public Location getDestination(Node node, Node n)",
    ],
    "content/region/asgarnia/burthorpe/handlers/HeroGuildPlugin.java": [
        "public boolean handle(Player player, Node node, String option)",
    ],
}
# Members of a spliced class its door methods name that are not themselves this port: recording stand-ins.
STUBS = {
    "RangingGuildPlugin": (
        "    /** Stand-in: the archery competition's pulse (not this port), recorded when it is run. */\n"
        "    private static final class ArcheryCompetitionPulse extends Pulse {\n"
        "        ArcheryCompetitionPulse(Player player, Scenery target) {}\n"
        "        @Override public boolean pulse() { return true; }\n"
        "    }\n"
    ),
}
SHELL_IMPORTS = """import static core.api.ContentAPIKt.*;
import core.api.ContentAPIKt;
import core.cache.def.impl.SceneryDefinition;
import core.game.component.Component;
import core.game.container.impl.EquipmentContainer;
import core.game.global.action.ClimbActionHandler;
import core.game.global.action.DoorActionHandler;
import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.plugin.Plugin;
import content.data.Quests;
import content.global.travel.EssenceTeleport;
"""
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/interaction/OptionHandler.java",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/IntType.kt",
    "core/plugin/Plugin.java",
    "core/plugin/Initializable.java",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/global/action/DoorActionHandler.java",
    "core/game/global/action/ClimbActionHandler.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/world/map/Location.kt",
    "core/game/world/map/MapDistance.java",
    "core/game/container/impl/EquipmentContainer.java",
    "content/global/travel/EssenceTeleport.kt",
    "content/data/Quests.kt",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged MiningGuildPlugin, ChefGuildDoorPlugin and ChampionsGuildDoor, and for FishingGuild, WizardGuildPlugin, "
    "WarriorsGuild, RangingGuildPlugin and HeroGuildPlugin their handle (RangingGuildPlugin's getDestination and "
    "WarriorsGuild's canEnter too) and newInstance's SceneryDefinition handler lines inserted verbatim from the pinned "
    "source into a shell of the same name (their dialogues, NPC handlers, interfaces, the archery competition and "
    "HeroGuildPlugin's JewelleryRechargePlugin are not compiled; RangingGuildPlugin's ArcheryCompetitionPulse is a "
    "recording stand-in), compiled with Kotlin 1.8.20/JDK 11. The Skills constants are pinned text spliced into an "
    "adapter shell; Location's withinDistance and getDistance carry Location.kt's bodies. Player (location, levels, "
    "equipment, interpreter, quest points and completion, music unlock, archery targets, pulse and interface "
    "managers), NPC.create, ContentAPI's getDynLevel, handleAutowalkDoor, handleDoor and hasRequirement, "
    "DoorActionHandler's getDestination and handleAutowalkDoorWithLocation, ClimbActionHandler's climb and "
    "climbLadder, EssenceTeleport and the definition's hasAction are recording adapters whose results come from "
    "declared case state; they are service inputs, not ports. The driver registers each class as ClassScanner does "
    "and calls its handle (or the listener's handler) and getDestination with a scenery of the id and tile an "
    "operation names. No option dispatch, live world, door walk, dialogue, quest framework or message splitting is "
    "established by this corpus."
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
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
    }


def shell(name, signatures):
    """A class of the original's package and name holding the door members taken verbatim from the pinned source."""
    text = read(SERVER / name).replace("\r", "")
    package = re.search(r"^package ([\w.]+);", text, re.M).group(1)
    simple = pathlib.PurePath(name).stem
    puts = re.findall(r"^\s*SceneryDefinition\.forId\(\d+\)\.getHandlers\(\)\.put\(\"[^\"]+\", this\);$", text, re.M)
    if not puts:
        raise RuntimeError(f"{name}: no scenery handler lines")
    members = [c.method(text, signature) for signature in signatures]
    body = "\n".join(["    @Override", "    public Plugin<Object> newInstance(Object arg) throws Throwable {",
                      *[line.rstrip() for line in puts], "        return this;", "    }", ""]
                     + ["    " + m + "\n" for m in members] + [STUBS.get(simple, "")])
    return f"package {package};\n{SHELL_IMPORTS}\n/** Shell: the door members of the pinned {simple}, verbatim. */\npublic final class {simple} extends OptionHandler {{\n{body}}}\n"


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
    for name, signatures in SPLICED.items():
        target = staged / "shells" / pathlib.PurePath(name).relative_to("content").with_suffix(".java")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(shell(name, signatures), encoding="utf-8", newline="\n")
        java.append(target)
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
    folder = ROOT / "fixtures/guild-doors"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Guild door fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original guild door cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original guild door cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
