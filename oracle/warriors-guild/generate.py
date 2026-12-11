"""The Warriors' Guild over a recording world.

The guild's classes and Pulse are compiled unchanged; every case runs in a class loader of its own. Java/Kotlin are the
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
RUN = ROOT / "runs/warriors-guild-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

WG = "content/region/asgarnia/burthorpe/handlers/wguild/"
UNMODIFIED = [
    WG + "WarriorsGuild.java",
    WG + "WGuildListeners.kt",
    WG + "dummy/DummyRoom.java",
    WG + "shot/ShotPutRoom.java",
    WG + "shot/DustHandListener.kt",
    WG + "animator/AnimationRoom.java",
    WG + "animator/AnimatedArmour.java",
    WG + "cyclopes/CyclopesRoom.java",
    WG + "barrel/BarrelRoom.java",
    WG + "catapult/CatapultRoom.java",
    "core/game/system/task/Pulse.java",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/interaction/InteractionListener.kt",
    "core/game/interaction/UseWithHandler.java",
    "core/game/dialogue/DialoguePlugin.java",
    "core/game/dialogue/DialogueInterpreter.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/entity/player/link/ActivityData.java",
    "core/game/node/entity/player/link/Settings.java",
    "core/game/node/entity/combat/ImpactHandler.java",
    "core/game/node/entity/combat/equipment/WeaponInterface.java",
    "core/game/container/Container.java",
    "core/game/container/impl/EquipmentContainer.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/world/map/Location.kt",
    "core/game/world/map/RegionManager.kt",
    "core/game/world/map/zone/MapZone.java",
    "core/tools/RandomFunction.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged WarriorsGuild (with ClaimTokenDialogue), WGuildListeners, DummyRoom, ShotPutRoom, DustHandListeners, "
    "AnimationRoom, AnimatedArmour, CyclopesRoom (with KamfreenaDial), BarrelRoom, CatapultRoom and Pulse, compiled with "
    "Kotlin 1.8.20/JDK 11 against ConstLib 1.4.28, each case in a class loader of its own (every static starts fresh). "
    "RandomFunction.random(int) and randomize(int) take the case's declared draws. The pulser (a list run in submission "
    "order, a pulse submitted during a tick first runs on the next), the player's containers, attributes, settings, locks, "
    "tokens, appearance, interfaces and dialogue senders, the landscape (declared objects), SceneryBuilder, ground items, "
    "projectiles, the pathfinder, force movement and the NPC base class are recording adapters whose answers come from "
    "declared case state; they are service inputs, not ports. WarriorsGuild's door branch is the guild-doors corpus's. "
    "No combat, zone monitor, interpreter, pulser or landscape is established by this corpus."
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
    staged = RUN / "adapters"
    if staged.exists():
        shutil.rmtree(staged)
    for path in sorted((HERE / "adapters").rglob("*")):
        if not path.is_file():
            continue
        text = read(path)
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
    for name in ["Boot.class"]:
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
    folder = ROOT / "fixtures/warriors-guild"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Warriors' Guild fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Warriors' Guild cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Warriors' Guild cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
