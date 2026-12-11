"""RangingGuildPlugin over a recording world: its dialogues, WarningInterface, ArcheryCompetitionPulse and
newInstance's registrations.

RangingGuildPlugin is compiled unchanged. Java/Kotlin are the test oracle only. --check never rewrites the fixture.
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
RUN = ROOT / "runs/ranging-guild-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

UNMODIFIED = [
    "content/region/kandarin/seers/handlers/RangingGuildPlugin.java",
]
# Read for provenance only: adapters stand in for these (the skill constants are spliced from Skills.java).
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/cache/def/impl/SceneryDefinition.java",
    "core/game/component/Component.java",
    "core/game/component/ComponentDefinition.java",
    "core/game/component/ComponentPlugin.java",
    "core/game/container/impl/EquipmentContainer.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/FacialExpression.java",
    "core/game/global/Skillcape.java",
    "core/game/global/action/ClimbActionHandler.java",
    "core/game/global/action/DoorActionHandler.java",
    "core/game/interaction/OptionHandler.java",
    "core/game/node/entity/combat/equipment/Ammunition.java",
    "core/game/node/entity/impl/Projectile.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/player/link/diary/DiaryType.java",
    "core/game/node/entity/skill/Skills.java",
    "core/game/system/task/Pulse.java",
    "core/game/world/map/RegionManager.kt",
    "core/plugin/ClassScanner.kt",
    "core/tools/RandomFunction.java",
    "content/global/skill/crafting/TanningProduct.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged RangingGuildPlugin, compiled with Kotlin 1.8.20/JDK 11 against ConstLib 1.4.28. The cases run "
    "newInstance's registrations, the dialogue plugins it initialises (RangingGuildDoorman 679, GuardDialogue 678, "
    "LeatherWorkerDialogue 680, ArmourSalesman 682, BowArrowSalesman 683, TribalWeaponSalesman 692, "
    "CompetitionJudge 693; TowerAdvisor, never initialised, is driven directly), WarningInterface's buttons and "
    "ArcheryCompetitionPulse's pulse. DialoguePlugin's npc/player/options/end helpers carry the original bodies over "
    "a recording DialogueInterpreter (sendDialogues, sendOptions, close); the player's containers, archery fields, "
    "skills, diary, properties, prayer bonus, pulse and interface managers, NPC chat and shops, RandomFunction, "
    "Ammunition/Projectile, RegionManager.getLocalNPCs, ClimbActionHandler, TanningProduct, Skillcape, setVarp, "
    "ClassScanner.definePlugin and the definitions are recording adapters whose answers come from declared case "
    "state; they are service inputs, not ports. The option handler's handle and getDestination are guild-doors' "
    "corpus. No dialogue interpreter, interface, container, projectile, pulse scheduling or live world is "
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
                      [ROOT / "runs/guild-doors-oracle/json-simple-1.1.1.jar", ROOT / "runs/brimhaven-dialogues-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/guild-doors-oracle/ConstLib-1.4.28.jar", ROOT / "runs/brimhaven-dialogues-oracle/ConstLib-1.4.28.jar"])
    java, kotlin = [], []
    for name in UNMODIFIED:
        path = SERVER / name
        read(path)
        (java if name.endswith(".java") else kotlin).append(path)
    for name in OBSERVED:
        read(SERVER / name)
    spliced = {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
    }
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
    folder = ROOT / "fixtures/ranging-guild"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Ranging Guild fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Ranging Guild cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Ranging Guild cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
