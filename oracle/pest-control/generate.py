"""The Pest Control game (activities, sessions, NPC classes, object and option handlers, zones) over a recording world.

The classes are compiled unchanged. Java is the test oracle only. --check never rewrites the fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / "runs/pest-control-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

PC = "content/minigame/pestcontrol/"
UNMODIFIED = [PC + n for n in [
    "PestControlActivityPlugin.java", "PestControlSession.java", "PCPortalNPC.java", "PCSquireNPC.java",
    "PCObjectHandler.java", "PCLanderZone.java", "PCIslandZone.java", "PestControlSquire.java", "VoidSealPlugin.java",
    "monsters/PCBrawlerNPC.java", "monsters/PCDefilerNPC.java", "monsters/PCRavagerNPC.java", "monsters/PCShifterNPC.java",
    "monsters/PCSpinnerNPC.java", "monsters/PCSplatterNPC.java", "monsters/PCTorcherNPC.java",
]] + [
    "core/game/world/map/Direction.java", "core/game/world/map/MapDistance.java", "core/game/world/map/Point.java",
    "core/game/world/map/path/ClipMaskSupplier.java",
]
# Read for provenance only: adapters stand in for these.
OBSERVED = [
    "core/api/ContentAPI.kt",
    "core/game/activity/ActivityManager.java",
    "core/game/activity/ActivityPlugin.java",
    "core/game/node/entity/npc/AbstractNPC.java",
    "core/game/node/entity/npc/NPC.java",
    "core/game/node/entity/Entity.java",
    "core/game/node/entity/player/Player.java",
    "core/game/node/scenery/Scenery.java",
    "core/game/node/scenery/SceneryBuilder.java",
    "core/game/world/map/Location.kt",
    "core/game/world/map/Region.java",
    "core/game/world/map/RegionManager.kt",
    "core/game/world/map/build/DynamicRegion.java",
    "core/game/world/map/zone/MapZone.java",
    "core/game/world/map/zone/ZoneBorders.java",
    "core/tools/RandomFunction.java",
    "core/tools/StringUtils.java",
]
JVM_FLAGS = ["-Xmx512m", "-XX:+UnlockExperimentalVMOptions", "-XX:hashCode=2", "-Dfile.encoding=UTF-8",
             "-Duser.language=en", "-Duser.country=US", "-Duser.variant="]
SCOPE = (
    "Unchanged PestControlActivityPlugin, PestControlSession, PCPortalNPC, PCSquireNPC, the seven pests of monsters/** "
    "(with TorcherSpell), PCObjectHandler, PCLanderZone, PCIslandZone, PestControlSquire and VoidSealPlugin, with Direction, "
    "MapDistance, Point and ClipMaskSupplier, compiled with javac (JDK 11). Recording adapters stand in for the rest (see "
    "oracle/pest-control/adapters/oracle/W.java): ActivityManager (register, then configure; start by name), ActivityPlugin "
    "and MapZone (leave, death and teleport defaults recorded), DynamicRegion (copies placed at declared bases with the "
    "case's scenery; players and objects by square, chunks by local x, y and plane), RegionManager (regions by id, scenery "
    "by tile, local players and NPCs by Euclidean distance, teleport tiles), Player, NPC and AbstractNPC (state the case "
    "declares and sets; changes recorded), Scenery (the original's equality), SceneryBuilder.replace, GameWorld (ticks, "
    "the pulser, the bot flags), the pulses (run each tick in submission order), RandomFunction (declared draws, "
    "Collections.shuffle through RANDOM.nextInt) and ContentAPI. The driver runs register, the activity pulse over "
    "ticks, start, leave, death, end, the session's members, the NPC classes' init, tick, onImpact, finalizeDeath, "
    "commenceDeath, isAttackable, shouldPreventStacking, spawnNPCs, heal, explode and teleport, the object handler, the "
    "lander and island zones, the squire's options and the void seal, comparing each step's trace and a snapshot of the "
    "package's fields. Not established: the combat swing handlers' canSwing overrides and TorcherSpell's casting, path "
    "finding, combat, the real region copy, chunk and NPC list order in a world, dialogues (SquireDialogue and the others "
    "are content-kit ports of their own) and the bots."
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
    simple = artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                      [ROOT / "runs/pest-control-reward-oracle/json-simple-1.1.1.jar", ROOT / "runs/fishing-trawler-oracle/json-simple-1.1.1.jar", ROOT / "runs/slayer-entrances-oracle/json-simple-1.1.1.jar",
                       ROOT / "runs/entrana-oracle/json-simple-1.1.1.jar"])
    java = []
    for name in UNMODIFIED:
        read(SERVER / name)
        java.append(SERVER / name)
    for name in OBSERVED:
        read(SERVER / name)
    spliced = {}
    staged = RUN / "adapters"
    if staged.exists():
        shutil.rmtree(staged)
    for path in sorted((HERE / "adapters").rglob("*.java")):
        text = read(path)
        for token, value in spliced.items():
            text = text.replace(token, value)
        target = staged / path.relative_to(HERE / "adapters")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")
        java.append(target)
    cp = os.pathsep.join(map(str, [classes, simple]))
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
                      javaVersion=version, jvmFlags=JVM_FLAGS, kinds=corpus.census(out), scope=SCOPE)
    folder = ROOT / "fixtures/pest-control"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Pest Control fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original Pest Control cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original Pest Control cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
