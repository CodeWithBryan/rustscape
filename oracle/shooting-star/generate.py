"""Shooting stars over a recording world.

ShootingStar, ShootingStarMiningPulse, ShootingStarPlugin, StarBonus, StarChartPlugin, StarSpriteDialogue, Pulse,
DialogueConst, Globals and TickUtils are compiled unchanged; every case runs in a class loader of its own. Java/Kotlin are the
test oracle only. --check never rewrites the fixture.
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
RUN = ROOT / "runs/shooting-star-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/global/activity/shootingstar/ShootingStar.kt",
    "content/global/activity/shootingstar/ShootingStarMiningPulse.kt",
    "content/global/activity/shootingstar/ShootingStarPlugin.kt",
    "content/global/activity/shootingstar/StarBonus.kt",
    "content/global/activity/shootingstar/StarChartPlugin.java",
    "content/global/activity/shootingstar/StarSpriteDialogue.kt",
    "core/game/system/task/Pulse.java",
    "core/tools/DialogueConst.kt",
    "core/tools/Globals.kt",
    "core/tools/TickUtils.kt",
]
# Read for provenance only: adapters stand in for these (the spliced members are named in SCOPE).
OBSERVED = [
    "core/ServerStore.kt",
    "core/api/ContentAPI.kt",
    "core/api/Commands.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/dialogue/DialogueFile.kt",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/EmptyPlugin.kt",
    "core/game/node/entity/skill/SkillPulse.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/impl/GameAttributes.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/container/Container.java",
    "core/game/world/repository/Repository.kt",
    "core/tools/RandomFunction.java",
    "content/data/skill/SkillingTool.java",
    "content/global/bots/ShootingStarBot.kt",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged ShootingStar (with ShootingStarType), ShootingStarMiningPulse, ShootingStarPlugin, StarBonus, StarChartPlugin, "
    "StarSpriteDialogue, Pulse, DialogueConst, Globals (colorize) and TickUtils, compiled with Kotlin 1.8.20/JDK 11 against "
    "ConstLib 1.4.28, each case in a class loader of its own (the companions start fresh). Spliced verbatim: SkillPulse's "
    "constructor, start, pulse and stop, RandomFunction.roll, ServerStore's getInt, getString and getBoolean and the "
    "SkillingTool constants. Kotlin's Random.Default answers the case's declared draws (Boot replaces Random.defaultRandom), "
    "RandomFunction.random(int) too, and Math.random() is the JDK's own generator seeded with the case's mathSeed. "
    "ServerStore archives, SceneryBuilder (a landscape list: remove and replace succeed for an added object and make it "
    "inactive), NPC construction/init/clear, ShootingStarBot, Repository/ContentAPI news, the player's skills, containers, "
    "attributes, pulse manager, dialogue senders, teleport, quest checks and the interaction/command registrations are "
    "recording adapters whose answers come from declared case state; they are service inputs, not ports. No scene, "
    "landscape, NPC, bot script, interpreter, line split, timer manager, container or teleport is established by this corpus."
)


def splices():
    store = read(SERVER / "core/ServerStore.kt")
    pulse = read(SERVER / "core/game/node/entity/skill/SkillPulse.java")
    random = read(SERVER / "core/tools/RandomFunction.java")
    tool = read(SERVER / "content/data/skill/SkillingTool.java")
    body = tool[tool.index("public enum SkillingTool {") + len("public enum SkillingTool {"):]
    constants = body[:body.index(";")]
    if constants.count("new Animation(") != 36:
        raise RuntimeError("SkillingTool constants differ from the 36 this adapter expects")
    return {
        "/* GET_INT */": c.method(store, "fun JSONObject.getInt(key: String, default: Int = 0): Int"),
        "/* GET_STRING */": c.method(store, "fun JSONObject.getString(key: String, default: String = \"nothing\"): String"),
        "/* GET_BOOLEAN */": c.method(store, "fun JSONObject.getBoolean(key: String, default: Boolean = false): Boolean"),
        "/* CONSTRUCTOR */": c.method(pulse, "public SkillPulse(Player player, T node)"),
        "/* START */": c.method(pulse, "public void start()"),
        "/* PULSE */": c.method(pulse, "public boolean pulse()"),
        "/* STOP */": c.method(pulse, "public void stop()"),
        "/* ROLL */": c.method(random, "public static boolean roll(int chance)"),
        "/* CONSTANTS */": constants,
    }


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
                      [ROOT / "runs/skill-items-oracle/json-simple-1.1.1.jar", ROOT / "runs/brimhaven-dialogues-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/skill-items-oracle/ConstLib-1.4.28.jar", ROOT / "runs/brimhaven-dialogues-oracle/ConstLib-1.4.28.jar"])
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
    boot = RUN / "boot"
    if boot.exists():
        shutil.rmtree(boot)
    (boot / "oracle").mkdir(parents=True)
    for name in ["Boot.class", "Draws.class"]:
        shutil.copyfile(classes / "oracle" / name, boot / "oracle" / name)
    cases = corpus.requests()
    source = RUN / "input.jsonl"
    source.write_text("".join(json.dumps(x) + "\n" for x in cases), encoding="utf-8", newline="\n")
    exe = c.JAVA_HOME / "bin" / ("java.exe" if os.name == "nt" else "java") if c.JAVA_HOME else "java"
    with source.open("rb") as stdin:
        boot_cp = os.pathsep.join(map(str, [boot, std, simple, consts]))
        p = subprocess.run(list(map(str, [exe, *JVM_FLAGS, "-cp", boot_cp, "oracle.Boot", classes])), cwd=ROOT, stdin=stdin, capture_output=True, timeout=1200)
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
    folder = ROOT / "fixtures/shooting-star"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Shooting star fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original shooting star cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original shooting star cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
