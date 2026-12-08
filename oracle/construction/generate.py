"""Unmodified construction sources (HouseManager's data, rooms, hotspots, decorations) over a recording world.

Java/Kotlin are the test oracle only. --check never rewrites the fixture.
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
RUN = ROOT / "runs/construction-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
spec = importlib.util.spec_from_file_location("compiler", ROOT / "oracle/login/generate.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
read, run = c.read, c.run
spec = importlib.util.spec_from_file_location("cases", HERE / "cases.py")
corpus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(corpus)

CONSTRUCTION = "content/global/skill/construction/"
UNMODIFIED = [
    CONSTRUCTION + "HouseManager.java",
    CONSTRUCTION + "Room.java",
    CONSTRUCTION + "RoomProperties.java",
    CONSTRUCTION + "Hotspot.kt",
    CONSTRUCTION + "BuildHotspot.java",
    CONSTRUCTION + "BuildHotspotType.java",
    CONSTRUCTION + "Decoration.java",
    CONSTRUCTION + "HousingStyle.java",
    CONSTRUCTION + "HouseLocation.java",
    CONSTRUCTION + "CrestType.kt",
    CONSTRUCTION + "BuildingUtils.java",
    CONSTRUCTION + "NailType.java",
    CONSTRUCTION + "Servant.java",
    CONSTRUCTION + "ServantType.java",
    "core/game/world/map/Direction.java",
    "core/game/world/map/path/ClipMaskSupplier.java",
    "core/game/world/map/Point.java",
]
# Read for provenance only: adapters stand in for these, or pinned text is spliced from them.
OBSERVED = [
    "core/game/node/entity/skill/Skills.java",
    "core/tools/StringUtils.java",
    "core/game/world/map/Location.kt",
    "core/game/node/entity/player/info/login/PlayerSaveParser.kt",
    "core/game/node/entity/player/info/login/PlayerSaver.kt",
]
JVM_FLAGS = ["-Xmx512m", "-Dfile.encoding=UTF-8", "-Duser.language=en", "-Duser.country=US", "-Duser.variant=", "-Djava.awt.headless=true"]
SCOPE = (
    "Complete unchanged HouseManager, Room, RoomProperties, Hotspot, BuildHotspot, BuildHotspotType, Decoration, "
    "HousingStyle, HouseLocation, CrestType, BuildingUtils, NailType, Servant, ServantType, Direction, Point and "
    "ClipMaskSupplier, compiled with Kotlin 1.8.20/JDK 11 against the pinned ConstLib 1.4.28 and json-simple 1.1.1 "
    "artifacts. One case dumps every construction table through the enums' own getters (house locations, styles, "
    "the dungeon wall ids, crests, room properties with their hotspots, build hotspots with their decorations and "
    "linked groups, decorations with tools, items, refunds, flatpacks and requirement texts, nails, servant types); "
    "Item.getName answers 'item<id>' because no item definitions are loaded, so the requirement texts carry that "
    "placeholder. The house cases run HouseManager.parse over save JSON parsed by json-simple (good, partial and "
    "malformed data: missing keys, bad numbers, out-of-range ordinals and hotspot indices, bad rotations, the "
    "crest default, servants with and without items, dungeons), createNewHouseAt, redecorate, the location, style "
    "and crest setters, hasHouse, hasDungeon, getRoomAmount, getPortalAmount, hasRoomAt, getBoundaries, "
    "getMaximumDimension and getMaximumRooms by Construction level, HouseLocation/HousingStyle.hasLevel, "
    "getEnterLocation before a region is built and Room.create, dumping the whole manager (rooms with their "
    "template chunk identity and every hotspot's decoration index) after each action. Recording adapters: the "
    "player (static levels from the case), Region/RegionChunk/RegionManager as chunk identities (Region.load "
    "recorded, nothing parsed), ContentAPI's log, Location's coordinate members. StringUtils.formatDisplayName and "
    "the Skills constants are pinned text spliced into adapter shells. Adapters throw when a member outside this "
    "corpus is reached (instances, scenery, pulses, packets, interfaces): no region building, decoration "
    "loading, building, removal, doors, servants' spawning or the zone is established by this corpus."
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
    import re
    return {
        "/* SKILL_CONSTANTS */": re.search(r"public static final int ATTACK = 0,[^;]*;", read(SERVER / "core/game/node/entity/skill/Skills.java")).group(),
        "/* FORMAT_DISPLAY_NAME */": c.method(read(SERVER / "core/tools/StringUtils.java"), "public static String formatDisplayName(String name)"),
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
    annotations = next(p for p in jars if p.name.startswith("annotations-"))
    simple = artifact(json.loads(read(ROOT / "oracle/auth/json.lock.json")), "json-simple-1.1.1.jar",
                      [ROOT / "runs/fletching-oracle/json-simple-1.1.1.jar", ROOT / "runs/gathering-oracle/json-simple-1.1.1.jar"])
    constants = json.loads(read(ROOT / "oracle/bank/constants.lock.json"))
    consts = artifact(constants, "ConstLib-1.4.28.jar",
                      [ROOT / "runs/fletching-oracle/ConstLib-1.4.28.jar", ROOT / "runs/bank-oracle/ConstLib-1.4.28.jar"])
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
    compile_cp = os.pathsep.join(map(str, [std, annotations, simple, consts]))
    cp = os.pathsep.join(map(str, [classes, std, annotations, simple, consts]))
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
    folder = ROOT / "fixtures/construction"
    if check:
        if (folder / "oracle.jsonl").read_bytes() != data or json.loads((folder / "provenance.json").read_text(encoding="utf-8")) != provenance:
            raise RuntimeError("Construction fixtures/provenance differ; inspect before regeneration")
        print(f"{len(out)} original construction cases reproduced.")
    else:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "oracle.jsonl").write_bytes(data)
        (folder / "provenance.json").write_text(json.dumps(provenance, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Generated {len(out)} original construction cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    generate(args.check)
