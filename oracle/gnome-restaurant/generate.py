"""Unmodified Gnome Restaurant (content/minigame/gnomecooking: the batta, bowl, cocktail and crunchy classes, the
deliveries' GCCompletionDialogue, DeliveryBoxHandler, GCRewardTokenHandler, GnomeTipper and GnomeCookingJob; the
stronghold's AluftGianneSnrDialogue, AluftGianneJrDialogue and BlurberryDialogue) over a recording world.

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
RUN = ROOT / "runs/gnome-restaurant-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/minigame/gnomecooking/DeliveryBoxHandler.kt",
    "content/minigame/gnomecooking/GCCompletionDialogue.kt",
    "content/minigame/gnomecooking/GCRewardTokenHandler.kt",
    "content/minigame/gnomecooking/GnomeCookingConstants.kt",
    "content/minigame/gnomecooking/GnomeCookingJob.kt",
    "content/minigame/gnomecooking/GnomeTipper.kt",
    "content/minigame/gnomecooking/battas/GnomeBattaCooker.kt",
    "content/minigame/gnomecooking/battas/GnomeBattaDishFiller.kt",
    "content/minigame/gnomecooking/battas/GnomeBattaGarnisher.kt",
    "content/minigame/gnomecooking/battas/GnomeBattaInterface.kt",
    "content/minigame/gnomecooking/battas/GnomeBattaPrepareHandler.kt",
    "content/minigame/gnomecooking/bowls/GnomeBowlCooker.kt",
    "content/minigame/gnomecooking/bowls/GnomeBowlGarnisher.kt",
    "content/minigame/gnomecooking/bowls/GnomeBowlInterface.kt",
    "content/minigame/gnomecooking/bowls/GnomeBowlPrepareHandler.kt",
    "content/minigame/gnomecooking/bowls/GnomebowlMouldFiller.kt",
    "content/minigame/gnomecooking/cocktails/CocktailCooker.kt",
    "content/minigame/gnomecooking/cocktails/CocktailFinisher.kt",
    "content/minigame/gnomecooking/cocktails/CocktailShakerHandler.kt",
    "content/minigame/gnomecooking/cocktails/GnomeCocktailInterface.kt",
    "content/minigame/gnomecooking/cocktails/PourMixerPlugin.kt",
    "content/minigame/gnomecooking/crunchies/GnomeCrunchyCooker.kt",
    "content/minigame/gnomecooking/crunchies/GnomeCrunchyGarnisher.kt",
    "content/minigame/gnomecooking/crunchies/GnomeCrunchyInterface.kt",
    "content/minigame/gnomecooking/crunchies/GnomeCrunchyPrepareHandler.kt",
    "content/minigame/gnomecooking/crunchies/GnomeCrunchyTrayFiller.kt",
    "content/region/kandarin/gnomestronghold/dialogue/AluftGianneSnrDialogue.kt",
    "content/region/kandarin/gnomestronghold/dialogue/AluftGianneJrDialogue.kt",
    "content/region/kandarin/gnomestronghold/dialogue/BlurberryDialogue.kt",
    "core/game/system/task/Pulse.java",
    "core/game/node/item/WeightedChanceItem.java",
    "core/game/dialogue/FacialExpression.java",
    "core/tools/Globals.kt",
    "core/tools/DialogueConst.kt",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/game/interaction/UseWithHandler.java",
    "core/game/interaction/NodeUsageEvent.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/dialogue/EmptyPlugin.kt",
    "core/game/container/Container.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/world/GameWorld.kt",
    "core/game/world/PulseRunner.kt",
    "core/plugin/ClassScanner.kt",
    "core/tools/RandomFunction.java",
    "core/cache/def/impl/ItemDefinition.java",
    "content/global/handlers/npc/NPCTalkListener.kt",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Complete unchanged content/minigame/gnomecooking (the batta, bowl, cocktail and crunchy cookers, fillers, "
    "garnishers, interfaces, prepare handlers, CocktailFinisher, CocktailShakerHandler and PourMixerPlugin; "
    "DeliveryBoxHandler, GCCompletionDialogue, GCRewardTokenHandler with RewardTokenActivationDialogue and "
    "DeliveryPulse, GnomeTipper, GnomeCookingJob, GnomeCookingConstants) and the stronghold's "
    "AluftGianneSnrDialogue (getJob, GnomeRestaurantPulse), AluftGianneJrDialogue and BlurberryDialogue, with Pulse, "
    "WeightedChanceItem, FacialExpression, Globals (colorize) and DialogueConst, compiled with Kotlin 1.8.20/JDK 11 "
    "against the pinned ConstLib 1.4.28 artifact. The Skills constants are pinned text spliced into an adapter shell. "
    "The Player (inventory and bank models, levels, experience, attributes, locks, animator, interface manager, "
    "packet dispatch, messages, dialogue interpreter), Item and NPC names (the case's declared names), "
    "ItemDefinition's and ComponentDefinition's handler maps, UseWithHandler, NodeUsageEvent, OptionHandler, "
    "ComponentPlugin, DialoguePlugin (the original npc, player, options and end bodies), DialogueFile's fields, "
    "GameWorld's pulser, RandomFunction (RANDOM's nextInt answered from the case's declared draws; "
    "rollWeightedChanceTable records the table and answers a declared row, its random(sum) and Collections.shuffle "
    "not reproduced), Kotlin's Array.random() (same-package stand-ins answering declared draws), "
    "System.currentTimeMillis (a same-package stand-in answering the case's now) and GlobalScope.launch (run at once "
    "on the caller's thread, a failure recorded) are recording adapters whose results come from declared case "
    "state; they are service inputs, not ports. The driver registers the classes as the class scan does, invokes "
    "the registered use, option and component handlers, opens and continues dialogues by key, runs "
    "GCCompletionDialogue's handle(0, 0) with the case's player, and runs the pulser's pending pulses once per "
    "\"pulses\" op in submission order; no use-with dispatch, interpreter, interface, NPCTalkListener, live world "
    "or real clock behaviour is established by this corpus."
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
                      [ROOT / "runs/sorceress-garden-oracle/json-simple-1.1.1.jar", ROOT / "runs/pyramid-plunder-oracle/json-simple-1.1.1.jar", ROOT / "runs/rogues-den-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/sorceress-garden-oracle/ConstLib-1.4.28.jar", ROOT / "runs/pyramid-plunder-oracle/ConstLib-1.4.28.jar", ROOT / "runs/rogues-den-oracle/ConstLib-1.4.28.jar"])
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
    folder = ROOT / "fixtures/gnome-restaurant"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Gnome Restaurant fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Gnome Restaurant cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Gnome Restaurant cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
