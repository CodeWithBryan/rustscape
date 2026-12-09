"""Run the unchanged HouseManager, Room and HouseZone over the region specification DSL and DynamicRegion on JDK 11.

Compiled unchanged: HouseManager, Room, RoomProperties, Hotspot, BuildHotspot, BuildHotspotType, Decoration,
HousingStyle, HouseLocation, CrestType, ServantType, HouseZone, BuildingUtils, BuildOptionPlugin, NailType, ConstructionInterface,
BuildRoomDialogue, RemovalDialogue, Servant, HouseServantDialogue, HouseServantPlugin, PulseType, IronmanMode,
BoneOfferPlugin, BurnerListener, ShieldBlessingPlugin, Bones, IntType, ConstructionDoorPlugin, LecternPlugin, TelescopePlugin, MagicStaff,
PortalChamberPlugin, PortalChamberDialogue, StaircasePlugin, ChairBenchPlugin, FireplacePlugin, the bedroom's ClockPlugin (its clock redirected), ShavingStandHandler and WardrobeHandler, CombatRing, the kitchen\'s AbstractContainer, LarderListener, ShelfListener, BeerBarrelInteraction and StoveInteraction, the costume room\'s StorageOptionPlugin, StorageInterface, Storable, StorableFamily, StorageContainer and StorageState, the workshop\'s ToolsPlugin, ClockmakersBenchPlugin, ArmourStand and EaselListener (with RepairItem, BarrowsEquipment and HeraldicProduct), PortalOptionPlugin (with its PortalDialogue), ConstructionGuideBook, RegionSpecification and the regionspec contracts,
Container, MapZone, Zone, ZoneRestriction, ZoneType, RegionZone, FacialExpression, EventHook/Event and the whole
dynamic-regions set (DynamicRegion, Region, RegionChunk, RegionManager, ChunkFlags, the parsers, Scenery,
Constructed, SceneryBuilder, SceneryDefinition, the scene packets with their contexts...). Original text inserted
at generation time: the dynamic-regions markers, ContentAPI getAttribute, setAttribute, removeAttribute,
registerLogoutListener, clearLogoutListener, ZoneBuilder.configure, BuildingUtils.isDoorHotspot and its animations,
IronmanManager.checkRestriction and isIronman, SawmillPlankInterface.Plank, DoorActionHandler's open, openFence,
getRotationPoint, getAdjacentDoor and getSecondDoor, ContentAPI storeBookInHouse. Everything else is a recording adapter
(adapters.py).

The cache input (map and landscape bytes, scenery definitions and XTEA keys of every region the corpus reaches:
the house style templates 7503 and 7759 among them) is exported from the pinned cache by `cargo xtask
construction-house-oracle`; this script never reads the cache itself. Every case runs in a class loader of its
own (oracle/global-items2/Boot.java). --check never rewrites a fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / 'runs/construction-house-oracle'
SERVER = ROOT / 'reference/server/Server/src/main'
FIXTURES = ROOT / 'fixtures/construction-house'
BOOT = ROOT / 'oracle/global-items2/Boot.java'


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


c = load('compiler', ROOT / 'oracle/login/generate.py')
activities = load('construction_house_activities', ROOT / 'oracle/activities/generate.py')
adapters = load('construction_house_adapters', HERE / 'adapters.py')
corpus = load('construction_house_cases', HERE / 'cases.py')

CONSTRUCTION = 'content/global/skill/construction/'
ACTIVITY_ONLY = {
    'core/game/activity/ActivityManager.java', 'core/game/activity/ActivityPlugin.java', 'core/game/activity/CutscenePlugin.java',
    'core/game/activity/Cutscene.kt', 'core/api/utils/CameraUtils.kt', 'core/plugin/Plugin.java',
}
ORIGINAL = [
    CONSTRUCTION + 'HouseManager.java',
    CONSTRUCTION + 'Room.java',
    CONSTRUCTION + 'RoomProperties.java',
    CONSTRUCTION + 'Hotspot.kt',
    CONSTRUCTION + 'BuildHotspot.java',
    CONSTRUCTION + 'BuildHotspotType.java',
    CONSTRUCTION + 'Decoration.java',
    CONSTRUCTION + 'HousingStyle.java',
    CONSTRUCTION + 'HouseLocation.java',
    CONSTRUCTION + 'CrestType.kt',
    CONSTRUCTION + 'ServantType.java',
    CONSTRUCTION + 'HouseZone.java',
    CONSTRUCTION + 'BuildingUtils.java',
    CONSTRUCTION + 'BuildOptionPlugin.java',
    CONSTRUCTION + 'NailType.java',
    CONSTRUCTION + 'ConstructionInterface.kt',
    CONSTRUCTION + 'BuildRoomDialogue.java',
    CONSTRUCTION + 'RemovalDialogue.java',
    CONSTRUCTION + 'Servant.java',
    CONSTRUCTION + 'npc/HouseServantDialogue.java',
    CONSTRUCTION + 'npc/HouseServantPlugin.java',
    CONSTRUCTION + 'decoration/chapel/BoneOfferPlugin.java',
    CONSTRUCTION + 'decoration/chapel/BurnerListener.kt',
    CONSTRUCTION + 'decoration/chapel/ShieldBlessingPlugin.kt',
    CONSTRUCTION + 'decoration/ConstructionDoorPlugin.kt',
    CONSTRUCTION + 'decoration/study/LecternPlugin.kt',
    CONSTRUCTION + 'decoration/study/TelescopePlugin.kt',
    CONSTRUCTION + 'decoration/portalchamber/PortalChamberPlugin.java',
    CONSTRUCTION + 'PortalOptionPlugin.java',
    CONSTRUCTION + 'ConstructionGuideBook.kt',
    CONSTRUCTION + 'decoration/portalchamber/PortalChamberDialogue.kt',
    CONSTRUCTION + 'decoration/workshop/WorkbenchListeners.kt',
    CONSTRUCTION + 'decoration/StaySeated.kt',
    CONSTRUCTION + 'FlatpackListener.kt',
    CONSTRUCTION + 'decoration/StaircasePlugin.java',
    CONSTRUCTION + 'decoration/ChairBenchPlugin.java',
    CONSTRUCTION + 'decoration/FireplacePlugin.java',
    CONSTRUCTION + 'decoration/bedroom/ShavingStandHandler.kt',
    CONSTRUCTION + 'decoration/bedroom/WardrobeHandler.kt',
    CONSTRUCTION + 'decoration/combatroom/CombatRing.java',
    CONSTRUCTION + 'decoration/kitchen/AbstractContainer.kt',
    CONSTRUCTION + 'decoration/kitchen/LarderListener.kt',
    CONSTRUCTION + 'decoration/kitchen/ShelfListener.kt',
    CONSTRUCTION + 'decoration/kitchen/BeerBarrelInteraction.kt',
    CONSTRUCTION + 'decoration/kitchen/StoveInteraction.kt',
    CONSTRUCTION + 'decoration/pohstorage/StorageOptionPlugin.kt',
    CONSTRUCTION + 'decoration/pohstorage/StorageInterface.kt',
    CONSTRUCTION + 'decoration/pohstorage/Storable.kt',
    CONSTRUCTION + 'decoration/pohstorage/StorableFamily.kt',
    CONSTRUCTION + 'decoration/pohstorage/StorageContainer.kt',
    CONSTRUCTION + 'decoration/pohstorage/StorageState.kt',
    CONSTRUCTION + 'decoration/questhall/MountedGlory.kt',
    CONSTRUCTION + 'decoration/skillhall/MountedCockatriceHead.kt',
    CONSTRUCTION + 'decoration/workshop/ToolsPlugin.kt',
    CONSTRUCTION + 'decoration/workshop/ClockmakersBenchPlugin.java',
    CONSTRUCTION + 'decoration/workshop/ArmourStand.kt',
    CONSTRUCTION + 'decoration/workshop/EaselListeners.kt',
    'content/data/RepairItem.kt',
    'content/global/handlers/item/equipment/BarrowsEquipment.kt',
    'content/global/skill/crafting/HeraldicProduct.kt',
    'core/api/DialUtils.kt',
    'core/game/dialogue/DialogueTopic.kt',
    'core/tools/DialogueConst.kt',
    'core/game/node/entity/combat/spell/MagicStaff.java',
    'content/global/skill/prayer/Bones.kt',
    'core/game/interaction/IntType.kt',
    'core/game/node/entity/impl/PulseType.java',
    'core/game/node/entity/player/link/IronmanMode.java',
    'core/api/regionspec/RegionSpecification.kt',
    'core/api/regionspec/contracts/ChunkSpecContract.kt',
    'core/api/regionspec/contracts/CloneRegionContract.kt',
    'core/api/regionspec/contracts/EmptyChunkContract.kt',
    'core/api/regionspec/contracts/EmptyRegionContract.kt',
    'core/api/regionspec/contracts/FillChunkContract.kt',
    'core/api/regionspec/contracts/RegionSpecContract.kt',
    'core/api/regionspec/contracts/UseExistingRegionContract.kt',
    'core/api/Container.kt',
] + [name for name in activities.ORIGINAL if name not in ACTIVITY_ONLY]
SCOPE = (
    'Unchanged HouseManager, Room, RoomProperties, Hotspot, BuildHotspot, BuildHotspotType, Decoration, HousingStyle, '
    'HouseLocation, CrestType, ServantType, HouseZone, BuildingUtils, BuildOptionPlugin (with its RemoveDialogue), NailType, '
    'ConstructionInterface, BuildRoomDialogue, RemovalDialogue, Servant, HouseServantDialogue, HouseServantPlugin, PulseType, '
    'IronmanMode, BoneOfferPlugin, BurnerListener, ShieldBlessingPlugin, Bones, IntType, ConstructionDoorPlugin, LecternPlugin, '
    'TelescopePlugin, MagicStaff, PortalChamberPlugin (with DirectPortalDialogue), PortalChamberDialogue, WorkbenchListeners, StaySeated, FlatpackListener, StaircasePlugin (with ClimbPohLadder and BuildDialogue), ChairBenchPlugin, FireplacePlugin, ShavingStandHandler, WardrobeHandler, CombatRing, AbstractContainer, LarderListener, ShelfListener, BeerBarrelInteraction, StoveInteraction, StorageOptionPlugin, StorageInterface, Storable, StorableFamily, StorageContainer, StorageState, MountedGlory, MountedCockatriceHead, ToolsPlugin, ClockmakersBenchPlugin, ArmourStand (with RepairItem and BarrowsEquipment), EaselListener (with HeraldicProduct), PortalOptionPlugin (with PortalDialogue, PluginManifest and PluginType), ConstructionGuideBook (GameSettings.isBeta added, the case\'s devMode and beta answers), DialUtils, DialogueTopic, DialogueConst, ClockPlugin (its one Calendar.getInstance().getTime() redirected to the minute the case\'s "minute" op sets), RegionSpecification with its contracts and Container on JDK 11 with '
    'Kotlin 1.8.20, over the unchanged MapZone, RegionZone, ZoneType, DynamicRegion, Region, RegionChunk, RegionManager, '
    'ChunkFlags, LandscapeParser, MapscapeParser, Scenery, Constructed, SceneryBuilder and SceneryDefinition with the real '
    'pinned cache regions, scenery definitions and XTEA keys of every region reached. Original text inserted: the '
    'dynamic-regions markers, ContentAPI getAttribute/setAttribute/removeAttribute/registerLogoutListener/'
    'clearLogoutListener, ZoneBuilder.configure, IronmanManager.checkRestriction/isIronman, SawmillPlankInterface.Plank and '
    'DoorActionHandler open/openFence/getRotationPoint/getAdjacentDoor/getSecondDoor, ContentAPI removeItemsIfPlayerHasEnough/replaceScenery/storeBookInHouse/setInterfaceText/setComponentVisibility/sendDialogueOptions/addDialogueAction. Recording adapters: Player and Entity members (house manager, '
    'attributes, properties, locks, animation, walking queue, pulse manager, interface manager, packet dispatch, dialogue '
    'interpreter, music player, skills, logout listeners, a 28-slot inventory model, rights, gender, ironman mode), ContentAPI setVarp/playAudio/removeTimer/removeAll/'
    'closeInterface/getDynLevel/inInventory/sendDialogueLines/sendInputDialogue (the handler kept for the case\'s answer)/Repository.getPlayerByName (the case\'s players)/addItemOrDrop (identity hashes in logged text written @hash)/'
    'submitWorldPulse/submitIndividualPulse/log, Graphics, sendPositionedGraphics, InteractionListener, '
    'RandomFunction.random(a, b) (scripted), the spellbook, bones-to-peaches flag, worn items and diary, InterfaceListener.onOpen, '
    'TeleTabsListener.TeleTabs (item ids), PlagueCityListeners (the attribute), DiaryType, ShootingStarPlugin.getStar (scripted ticks), Rune (item ids), Quests.DESERT_TREASURE (scripted completion), closeSingleTab, NPC (init, clear, walk radius, invisibility, movement locks), a bank model, '
    'UseWithHandler, Animation, ItemDefinition names ("item <id>"), '
    'RandomFunction.getRandom (scripted), DialoguePlugin/DialogueInterpreter, OptionHandler, ClassScanner, InterfaceListener, '
    'the workshop\'s scripts, forceMove and timers (a tick model; animation durations, the animator\'s animation, animationFinished and a hostile NPC answered by the case), InteractionListener.onUseWith, InterfaceListener.onClose, the kitchen\'s ContentAPI addItem/freeSlots/sendDialogue/openDialogue, the costume room\'s packetDispatch.sendInterfaceConfig (recorded "interfaceConfig"), getItemName ("item <id>", not recorded), the player\'s POH storage state, the benches\' SirReniteeDialogueFile.ATTRIBUTE_CREST, ContentAPI hasLevelDyn and openDialogue of a dialogue key, Item.getCharge (1000, a new item\'s), Quests (each completion answered "quest<NAME>", else "desertTreasure") and GameSettings ("2009Scape"), secondsToTicks, DialogueFile (showTopics inserted) and the DialogueInterpreter\'s DialogueFile open/handle/close, DialogueInterpreter.addAction (the PacketProcessor\'s first action run by the case\'s "action" op), ForceMovement.run and the interaction locks (recorded), a pulse\'s stop() as PulseManager.clear runs it (the case\'s "stopPulses" op), GameWorld (a fixed-order pulser), the session '
    'and the zone monitor. Players are placed into chunk player lists directly (RegionManager.move is not run).'
)


def markers():
    read = lambda name: c.read(SERVER / name)
    inserted = activities.markers()
    c.SOURCES.update(activities.c.SOURCES)
    api = read('core/api/ContentAPI.kt')
    doors = read('core/game/global/action/DoorActionHandler.java')
    inserted.update({
        'ORIGINAL_REGISTER_LOGOUT_LISTENER': c.method(api, 'fun registerLogoutListener(player: Player, key: String, handler: (p: Player) -> Unit) {'),
        'ORIGINAL_CLEAR_LOGOUT_LISTENER': c.method(api, 'fun clearLogoutListener(player: Player, key: String) {'),
        'ORIGINAL_FORMAT_DISPLAY_NAME': c.method(read('core/tools/StringUtils.java'), 'public static String formatDisplayName(String name) {'),
        'ORIGINAL_IS_DOOR_HOTSPOT': c.method(read(CONSTRUCTION + 'BuildingUtils.java'), 'public static boolean isDoorHotspot(Scenery object) {'),
        'ORIGINAL_CHECK_RESTRICTION': c.method(read('core/game/node/entity/player/link/IronmanManager.java'), 'public boolean checkRestriction(IronmanMode mode) {'),
        'ORIGINAL_CHECK_RESTRICTION_STANDARD': c.method(read('core/game/node/entity/player/link/IronmanManager.java'), 'public boolean checkRestriction() {'),
        'ORIGINAL_IS_IRONMAN': c.method(read('core/game/node/entity/player/link/IronmanManager.java'), 'public boolean isIronman() {'),
        'ORIGINAL_PLANK': c.method(read('content/global/handlers/iface/SawmillPlankInterface.java'), 'public enum Plank {'),
        'ORIGINAL_DOOR_OPEN': c.method(doors, 'public static void open(Scenery object, Scenery second, int replaceId, int secondReplaceId, boolean clip, int restoreTicks, boolean fence) {'),
        'ORIGINAL_DOOR_OPEN_FENCE': c.method(doors, 'private static void openFence(Scenery object, Scenery second, int replaceId, int secondReplaceId, boolean clip, int restoreTicks) {'),
        'ORIGINAL_DOOR_ROTATION_POINT': c.method(doors, 'public static Point getRotationPoint(int rotation) {'),
        'ORIGINAL_DOOR_ADJACENT': c.method(doors, 'private static Scenery getAdjacentDoor(Location location, int type) {'),
        'ORIGINAL_DOOR_SECOND': c.method(doors, 'public static Scenery getSecondDoor(Scenery object, Entity entity) {'),
        'ORIGINAL_REMOVE_ITEMS_IF_ENOUGH': c.method(api, 'fun removeItemsIfPlayerHasEnough(player: Player, vararg items: Item): Boolean {'),
        'ORIGINAL_REPLACE_SCENERY': c.method(api, 'fun replaceScenery(toReplace: Scenery, with: Int, forTicks: Int, loc: Location? = null) {'),
        'ORIGINAL_STORE_BOOK': c.method(api, 'fun storeBookInHouse(player: Player, itemId: Int): Boolean {'),
        'ORIGINAL_STORE_BOOK_NODE': c.method(api, 'fun storeBookInHouse(player: Player, node: Node): Boolean {'),
        'ORIGINAL_SET_INTERFACE_TEXT': c.method(api, 'fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) {'),
        'ORIGINAL_SEND_DIALOGUE_OPTIONS': c.method(api, 'fun sendDialogueOptions(player: Player, title: String, vararg options: String) {'),
        'ORIGINAL_ADD_DIALOGUE_ACTION': c.method(api, 'fun addDialogueAction(player: Player, action: core.game.dialogue.DialogueAction) {'),
        'ORIGINAL_SET_COMPONENT_VISIBILITY': c.method(api, 'fun setComponentVisibility(player: Player, iface: Int, child: Int, hide: Boolean) {'),
        'ORIGINAL_ZONE_BUILDER_CONFIGURE': c.method(read('core/game/world/map/zone/ZoneBuilder.java'), 'public static void configure(MapZone zone) {'),
    })
    inserted['ORIGINAL_SHOW_TOPICS'] = c.method(read('core/game/dialogue/DialogueFile.kt'), 'fun showTopics(vararg topics: Topic<*>, title: String = "Select an Option"): Boolean {')
    clock = read(CONSTRUCTION + 'decoration/bedroom/ClockPlugin.java')
    if clock.count('Calendar.getInstance().getTime()') != 1:
        raise RuntimeError('ClockPlugin: expected one Calendar.getInstance().getTime()')
    inserted['ORIGINAL_CLOCK_PLUGIN'] = clock.replace('Calendar.getInstance().getTime()', 'oracle.Support.clock()')
    return inserted


def build():
    lock = activities.regions.verify_pins()
    RUN.mkdir(parents=True, exist_ok=True)
    jars = c.artifacts()
    stdlib = next(path for path in jars if path.name.startswith('kotlin-stdlib-'))
    libs = [stdlib]
    for name, lock_path in [('json-simple-1.1.1.jar', 'oracle/auth/json.lock.json'), ('ConstLib-1.4.28.jar', 'oracle/bank/constants.lock.json')]:
        pin = json.loads(c.read(ROOT / lock_path))['sha256']
        jar = RUN / name
        # Pinned by hash; this generator never downloads. Place the artifact here from another oracle's run directory.
        if not jar.is_file() or hashlib.sha256(jar.read_bytes()).hexdigest() != pin:
            raise RuntimeError(f'{jar} is missing or differs from its pin')
        libs.append(jar)
    kotlin, java = [], []
    for name in ORIGINAL:
        path = SERVER / name
        c.read(path)
        (kotlin if path.suffix == '.kt' else java).append(path)
    inserted = markers()
    folder = RUN / 'adapters'
    if folder.exists():
        shutil.rmtree(folder)
    for name, text in sorted(adapters.ADAPTERS.items()):
        for marker, original in inserted.items():
            text = text.replace(f'/* {marker} */', original)
        if 'ORIGINAL_' in text:
            raise RuntimeError(f'Unfilled marker in {name}')
        target = folder / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding='utf-8', newline='\n')
        (kotlin if target.suffix == '.kt' else java).append(target)
    for name in ['oracle/construction-house/adapters.py', 'oracle/construction-house/cases.py', 'oracle/activities/adapters.py',
                 'oracle/dynamic-regions/adapters.py', 'oracle/activities/generate.py', 'oracle/dynamic-regions/generate.py']:
        c.read(ROOT / name)
    c.read(HERE / 'Support.java')
    java.append(HERE / 'Support.java')
    c.read(BOOT)
    classes = RUN / 'classes'
    if classes.exists():
        shutil.rmtree(classes)
    classes.mkdir()
    c.run(['java', '-Xmx1g', '-cp', os.pathsep.join(map(str, jars)), 'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler', '-no-stdlib', '-no-reflect',
           '-jvm-target', '11', '-nowarn', '-classpath', os.pathsep.join(map(str, libs)), '-d', classes, *kotlin, *java])
    classpath = os.pathsep.join(map(str, [classes, *libs]))
    c.run(['javac', '--release', '11', '-encoding', 'UTF-8', '-nowarn', '-cp', classpath, '-d', classes, *java])
    boot = RUN / 'boot'
    if boot.exists():
        shutil.rmtree(boot)
    boot.mkdir()
    c.run(['javac', '--release', '11', '-encoding', 'UTF-8', '-nowarn', '-d', boot, BOOT])
    return lock, os.pathsep.join(map(str, [boot, *libs])), classes


def execute(classpath, classes, cases, cache, discover):
    executable = c.JAVA_HOME / 'bin' / ('java.exe' if os.name == 'nt' else 'java') if c.JAVA_HOME else 'java'
    payload = ''.join(json.dumps(case) + '\n' for case in cases).encode()
    result = subprocess.run([str(executable), '-Xmx2g', f'-Doracle.cache={cache}', f'-Doracle.discover={str(bool(discover)).lower()}',
                             '-Dfile.encoding=UTF-8', '-Duser.language=en', '-Duser.country=US', '-Djava.awt.headless=true',
                             '-cp', classpath, 'oracle.boot.Boot', str(classes)], input=payload, cwd=ROOT, capture_output=True, timeout=3600)
    if result.returncode:
        raise RuntimeError(result.stderr.decode(errors='replace') + result.stdout.decode(errors='replace')[-2000:])
    rows = [json.loads(text) for text in result.stdout.decode('utf-8').splitlines() if text]
    if len(rows) != len(cases):
        raise RuntimeError(f'{len(rows)} results for {len(cases)} cases')
    return rows


def generate(check, cache, discover):
    if cache is None:
        raise RuntimeError('--cache-input is required: run `cargo xtask construction-house-oracle`')
    cache_bytes = cache.read_bytes()
    lock, classpath, classes = build()
    cases = list(corpus.cases())
    rows = execute(classpath, classes, cases, cache, discover)
    if discover:
        missing = sorted({name for row in rows for name in row})
        discover.write_text(json.dumps(missing) + '\n', encoding='utf-8')
        print(f'{len(missing)} unsupplied cache archives.')
        return
    for row, case in zip(rows, cases):
        if {k: v for k, v in row.items() if k != 'expected'} != case:
            raise RuntimeError('the oracle transport changed a case')
    (RUN / 'last.jsonl').write_text(''.join(json.dumps(row, sort_keys=True) + '\n' for row in rows), encoding='utf-8')
    data = ''.join(json.dumps(row, sort_keys=True, separators=(',', ':'), ensure_ascii=False) + '\n' for row in rows).encode('utf-8')
    c.read(pathlib.Path(__file__))
    c.read(ROOT / 'oracle/login/generate.py')
    operations, events, errors = {}, {}, {}
    for row in rows:
        for op, step in zip(row['ops'], row['expected']):
            operations[op['op']] = operations.get(op['op'], 0) + 1
            if 'error' in step['result']:
                errors[step['result']['error']] = errors.get(step['result']['error'], 0) + 1
            for event in step['events']:
                events[event[0]] = events.get(event[0], 0) + 1
    coverage = dict(actions=sum(operations.values()), operations=dict(sorted(operations.items())), events=dict(sorted(events.items())),
                    errors=dict(sorted(errors.items())), groups=corpus.groups(cases))
    for needed in corpus.NEEDED_EVENTS:
        if needed not in events:
            raise RuntimeError(f'the corpus never reaches {needed}')
    provenance = dict(
        format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows), fixtureSha256=hashlib.sha256(data).hexdigest(),
        cacheSha256=hashlib.sha256(cache_bytes).hexdigest(), coverage=coverage, sourceHashAlgorithm='sha256, CR removed', kotlinCompiler='1.8.20',
        locale='en-US', original=ORIGINAL, scope=SCOPE)
    summary = f'{len(rows)} original construction house cases ({coverage["actions"]} actions)'
    if check:
        if ((FIXTURES / 'oracle.jsonl').read_bytes() != data or (FIXTURES / 'cache.json').read_bytes() != cache_bytes
                or json.loads((FIXTURES / 'provenance.json').read_text(encoding='utf-8')) != provenance):
            raise RuntimeError('construction house fixtures/provenance differ; inspect before regeneration')
        print(f'{summary} reproduced.')
    else:
        FIXTURES.mkdir(parents=True, exist_ok=True)
        (FIXTURES / 'oracle.jsonl').write_bytes(data)
        (FIXTURES / 'cache.json').write_bytes(cache_bytes)
        (FIXTURES / 'provenance.json').write_text(json.dumps(provenance, sort_keys=True, indent=2) + '\n', encoding='utf-8')
        print(f'Generated {summary}.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    parser.add_argument('--cache-input', type=pathlib.Path)
    parser.add_argument('--discover', type=pathlib.Path, help='write the cache archives the corpus reaches but the input lacks')
    parser.add_argument('--skip-compile', action='store_true', help='accepted for the shared exporter; the classes are rebuilt')
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    activities.c.JAVA_HOME = c.JAVA_HOME
    activities.regions.c.JAVA_HOME = c.JAVA_HOME
    generate(args.check, args.cache_input, args.discover)
