"""Run the unchanged quest framework on JDK 11 and record what it does.

Compiled unchanged: Quest, QuestRepository, Quests, Requirement.kt, QuestTabUtils,
Globals.kt, CommandSet, QuestCommandSet and CooksAssistant. The members named in
`markers` are original text inserted into the adapters of adapters.py at generation
time: the ContentAPI quest functions, ClassScanner's QUEST branch, the Log enum and
the Skills constants. Everything else is a recording adapter answering from the case.
Java/Kotlin are test oracles only; --check never rewrites a fixture.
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
RUN = ROOT / 'runs/quests-oracle'
SERVER = ROOT / 'reference/server/Server/src/main'
FIXTURES = ROOT / 'fixtures/quests'
# The corpus is written in SHARDS files of consecutive rows (oracle-1.jsonl ...), each under GitHub's 100 MB file
# limit; their concatenation, in order, is the corpus (fixtureSha256 hashes it). tests/quests.rs includes each.
SHARDS = 8


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


c = load('compiler', ROOT / 'oracle/login/generate.py')
adapters = load('quests_adapters', HERE / 'adapters.py')
corpus = load('quests_cases', HERE / 'cases.py')

UNCHANGED = [
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'content/data/Quests.kt',
    'core/game/requirement/Requirement.kt',
    'content/global/handlers/iface/tabs/QuestTabUtils.kt',
    'core/tools/Globals.kt',
    'core/game/system/command/sets/CommandSet.kt',
    'core/game/system/command/sets/QuestCommandSet.kt',
    'content/region/misthalin/lumbridge/quest/cooksassistant/CooksAssistant.kt',
    'content/region/misthalin/lumbridge/quest/runemysteries/RuneMysteries.java',
    'content/region/asgarnia/taverley/quest/WolfWhistle.java',
    'content/region/asgarnia/taverley/quest/DruidicRitual.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt',
    'content/region/desert/alkharid/quest/princealirescue/PrinceAliRescue.java',
    'content/region/misthalin/quest/priestinperil/PriestInPeril.java',
    'content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt',
    'content/region/misthalin/lumbridge/quest/lostcity/LostCity.kt',
    'content/region/kandarin/ardougne/quest/plaguecity/PlagueCity.kt',
    'content/region/fremennik/rellekka/quest/thefremenniktrials/FremennikTrials.kt',
    'content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribe.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/region/misthalin/digsite/quest/thedigsite/TheDigSite.kt',
    'content/region/misthalin/varrock/quest/gertrude/GertrudesCat.java',
    'content/region/fremennik/lighthouse/quest/horror/HorrorFromTheDeep.kt',
    'content/region/misthalin/lumbridge/quest/sheepshearer/SheepShearer.kt',
    'content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotion.kt',
    'content/region/kandarin/quest/tree/TreeGnomeVillage.kt',
    'content/region/kandarin/ardougne/quest/clocktower/ClockTower.kt',
    'content/region/kandarin/ardougne/quest/monksfriend/MonksFriend.kt',
    'content/region/kandarin/quest/waterfall/WaterfallQuest.kt',
    'content/region/asgarnia/falador/quest/doricsquest/DoricsQuest.kt',
    'content/region/misthalin/draynor/quest/vampire/VampireSlayer.java',
    'content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasure.java',
    'content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhost.java',
    'content/region/misthalin/draynor/quest/ernest/ErnestTheChicken.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BlackKnightsFortress.java',
    'content/region/asgarnia/falador/quest/TheKnightsSword.java',
    'content/region/misthalin/varrock/quest/romeo/RomeoJuliet.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/region/misthalin/wiztower/quest/ImpCatcher.java',
    'content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java',
    'content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GoblinDiplomacy.java',
    'content/region/morytania/quest/naturespirit/NatureSpiritQuest.kt',
    'content/region/morytania/quest/creatureoffenkenstrain/CreatureOfFenkenstrain.kt',
    'content/region/morytania/quest/hauntedmine/HauntedMine.kt',
    'content/region/morytania/quest/lairoftarn/LairOfTarn.kt',
    'core/game/world/map/path/ClipMaskSupplier.java',
    'content/region/asgarnia/taverley/quest/witchshouse/WitchsHouse.java',
    'content/region/kandarin/quest/scorpioncatcher/ScorpionCatcher.kt',
    'content/region/karamja/quest/junglepotion/JunglePotion.kt',
    'content/region/asgarnia/burthorpe/quest/heroesquest/HeroesQuest.kt',
    'content/region/asgarnia/burthorpe/quest/trollstronghold/TrollStronghold.kt',
    'content/region/misthalin/varrock/quest/familycrest/FamilyCrest.kt',
    'content/region/misthalin/lumbridge/quest/tearsofguthix/TearsOfGuthix.kt',
    'core/api/EquipmentSlot.kt',
    'content/region/kandarin/seers/quest/merlinsquest/MerlinCrystal.java',
    'content/region/kandarin/ardougne/quest/hazeelcult/HazeelCult.kt',
    'content/region/kandarin/ardougne/quest/arena/FightArena.kt',
    'content/region/kandarin/ardougne/quest/sheepherder/SheepHerder.java',
]
API = [
    'fun getQuestPoints(player: Player): Int',
    'fun getQuestStage(player: Player, quest: Quests): Int',
    'fun setQuestStage(player: Player, quest: Quests, stage: Int)',
    'fun isQuestInProgress(player: Player, quest: Quests, startStage: Int, endStage: Int): Boolean',
    'fun isQuestStarted(player: Player, quest: Quests): Boolean',
    'fun isQuestComplete(player: Player, quest: Quests): Boolean',
    'fun getQuest(player: Player, quest: Quests): Quest',
    'fun startQuest(player: Player, quest: Quests): Boolean',
    'fun finishQuest(player: Player, quest: Quests)',
    'fun hasRequirement(player: Player, req: QuestReq, message: Boolean = true) : Boolean',
    '@JvmOverloads\nfun hasRequirement(player: Player, quest: Quests, message: Boolean = true) : Boolean',
    'fun requireQuest(player: Player, quest: Quests, message: String) : Boolean',
    'fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean',
    'fun amountInInventory(player: Player, id: Int): Int {',
    'fun rewardXP(player: Player, skill: Int, amount: Double) {',
    'fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {',
    'fun <T> setAttribute(entity: Entity, attribute: String, value: T) {',
    'fun removeAttribute(entity: Entity, attribute: String) {',
    'fun removeAttributes(entity: Entity, vararg attributes: String) {',
    'fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean {',
    'fun sendString(\n    player: Player,\n    string: String,',
    'fun sendItemZoomOnInterface(player: Player, iface: Int, child: Int, item: Int, zoom: Int = 230) {',
]
# org.rs09.consts.Vars values the quest table resolves from ConstLib (tools/port_quests.py, CONSTLIB).
VARS = {'VARP_QUEST_CHOMPY': 293}
SCOPE = (
    'Unchanged Quest, QuestRepository, Quests, Requirement.kt (SkillReq, QuestReq, QPReq, QPCumulative, QuestRequirements), '
    'QuestTabUtils, Globals.kt (colorize), CommandSet, QuestCommandSet, CooksAssistant, RuneMysteries, WolfWhistle, DruidicRitual, PriestInPeril, PrinceAliRescue, DragonSlayer, LostCity, DeathPlateau, PlagueCity, FremennikTrials, LostTribe, GertrudesCat, DesertTreasure, TheDigSite, SheepShearer, WitchsPotion, DoricsQuest, VampireSlayer, PiratesTreasure, HorrorFromTheDeep, RestlessGhost, ErnestTheChicken, BlackKnightsFortress, TheKnightsSword, RomeoJuliet, WaterfallQuest, MonksFriend, ClockTower, TreeGnomeVillage, GoblinDiplomacy, ShieldofArrav, WitchsHouse, ScorpionCatcher, JunglePotion, MerlinCrystal (its fifteen defined plugins compile-only stand-ins), HazeelCult (with HazeelCultListeners\' companion constants, original lines), FightArena (Properties.getCombatLevel recorded, answered from the case\'s "combat"), SheepHerder (the public NPC constructor, setWalks, setRespawn, init and setDirection recorded; HerderSheepNPC a stand-in of its super call; a Direction of the constants), TearsOfGuthix (with core/api/EquipmentSlot.kt; a compile-only ContentAPI getItemFromEquipment, reached only by the companion\'s isHandsFree), NatureSpiritQuest, CreatureOfFenkenstrain, HauntedMine (with LairOfTarn.kt, its companion of constants, and ClipMaskSupplier.java, the interface of its GhostClipper), ImpCatcher, DemonSlayer (its nested CaptainRovinDialogue over a compile-only DialoguePlugin, never opened), HeroesQuest, TrollStronghold and FamilyCrest on JDK 11 with Kotlin 1.8.20 and the '
    'published ConstLib 1.4.28. Original text inserted into adapters at generation time: Container.containsItem and containItems, Skills.hasLevel, Player.hasItem and RandomFunction\'s random(a, b) and random(maxValue) (over a recorded RANDOM.nextInt answered from the case\'s draw); the ContentAPI functions getQuestPoints, '
    'getQuestStage, setQuestStage, isQuestInProgress, isQuestStarted, isQuestComplete, getQuest, startQuest, finishQuest, both '
    'hasRequirement overloads, requireQuest, inInventory, rewardXP, getAttribute, setAttribute, removeAttribute, removeAttributes, hasLevelStat, sendString and sendItemZoomOnInterface; NSUtils\' hasPlacedFungus, hasPlacedCard and cleanupAttributes (an NSUtils object of those three only: NatureSpiritQuest\'s journal and finish call no other); ClassScanner\'s QUEST branch; Script.kt\'s QueueStrength; the Log enum; the Skills constants and SKILL_NAME. '
    'Everything else is a recording adapter answering from the case: varps (set and getVarp), varbits, jingles, logging, getStatLevel, ContentAPI '
    'sendMessage/openInterface/closeInterface/setInterfaceText, PacketDispatch strings/messages/run scripts/item zoom, '
    'InterfaceManager.open/openInfoBars/closeChatbox, Player.sendMessage/getLocation/unlock, Entity.hook/unhook (the event class and the hook\'s class; DragonSlayer\'s hooks and LostCity\'s DramenTreeHook bodies are never run, and TreeSpiritNPC is an empty stand-in), the bank\'s contains (DragonSlayer, Player.hasItem) and the equipment\'s (Player.hasItem), SavedData getDragonSlayerAttribute (DragonSlayer), NPC.create, ContentAPI queueScript (the script kept for run_queued), ContentAPI inEquipment (DesertTreasure\'s updateVarps, answered from the case\'s "equipment"), ContentAPI inBank (TrollStronghold\'s journal, answered from the case\'s "bank" and "bankSecondary"), ContentAPI addItem (FamilyCrest\'s finish: the inventory\'s add(item), answered by the case\'s "room"), stopExecuting, openDialogue and addItemOrDrop, Entity.setAttribute of a Boolean or an Integer (recorded; HeroesQuest.reset\'s swapGang, FamilyCrest\'s finish through ContentAPI setAttribute), standard output discarded (HeroesQuest.reset\'s println, not modelled), attributes (the Entity\'s and the GameAttributes object\'s; a whole number of the case is an Integer), the inventory (contains, add(item, player), add(item)), GroundItemManager.create(item, player) and create(item, location, player), ClassScanner.definePlugins (its loop original, each definePlugin recorded) with compile-only stand-ins for the four plugins PrinceAliRescue defines, the eighteen DragonSlayer defines and ErnestTheChicken\'s nested AbstractNPCs over a compile-only AbstractNPC (never run) the three plugins BlackKnightsFortress defines, the ten ShieldofArrav defines and the seven DemonSlayer defines, the five-argument PacketDispatch sendItemZoomOnInterface, PacketDispatch sendModelOnInterface and sendAngleOnInterface (TheDigSite\'s reward screen), PacketDispatch sendSceneryAnimation (not modelled), Skills.addExperience/getLevel/getStaticLevel, FamiliarManager hasFamiliar (from the case) and summon, ContentAPI addItemOrBank (GertrudesCat), ContentAPI getVarbit (HorrorFromTheDeep\'s journal, answered from the case\'s "varbits"), RegionManager.getObject and SceneryBuilder.replace (ImpCatcher\'s table, answered from the case\'s "scenery"), Repository.getPlayerByName and '
    'the quest classes of the case (CaseQuest: each member the case overrides is recorded). Quest.finish\'s `new Random()` is '
    'redirected in the compiled class file (oracle/quests/Rewrite.java) to `new Random(seed)`, the seed recorded as a new_random '
    'event (1, 2, ... per case), and TearsOfGuthix\'s companion\'s `System.currentTimeMillis()` to a recorded current_time_millis '
    'answered from the case\'s "now" (Skills.getTotalXp likewise from its "totalXp"); the sources are unchanged. The 67 registered quest classes\' '
    'constructor values (world/quests/table.rs ORIGINAL) come from tools/port_quests.py over the sources, not from this corpus; '
    'their Quests, QuestRequirements and getNameForButton tables are compared here (provenance tables).'
)


def lines(text, prefix):
    found = [candidate.strip() for candidate in text.split('\n') if candidate.strip().startswith(prefix)]
    if not found:
        raise RuntimeError(f'no line starts with {prefix}')
    return '\n    '.join(found)


def markers():
    read = lambda name: c.read(SERVER / name)
    logger = read('core/tools/SystemLogger.kt')
    log = logger[logger.index('enum class Log {'):]
    log = log[:log.index('}') + 1]
    skills = read('core/game/node/entity/skill/Skills.java')
    api = read('core/api/ContentAPI.kt')
    scanner = read('core/plugin/ClassScanner.kt')
    script = read('core/game/interaction/Script.kt')
    container = read('core/game/container/Container.java')
    player = read('core/game/node/entity/player/Player.java')
    random = read('core/tools/RandomFunction.java')
    nsutils = read('content/region/morytania/quest/naturespirit/NSUtils.kt')
    hazeel = read('content/region/kandarin/ardougne/quest/hazeelcult/HazeelCultListeners.kt')
    return {
        'ORIGINAL_CONTAINS_ITEM': c.method(container, 'public boolean containsItem(Item item)').replace('(Item item)', '(core.game.node.item.Item item)'),
        'ORIGINAL_CONTAIN_ITEMS': c.method(container, 'public boolean containItems(int... itemIds)'),
        'ORIGINAL_HAS_LEVEL': c.method(skills, 'public boolean hasLevel(int skillId, int i)'),
        'ORIGINAL_HAS_ITEM': c.method(player, 'public boolean hasItem(Item item)').replace('(Item item)', '(core.game.node.item.Item item)'),
        'ORIGINAL_LOG': log,
        'ORIGINAL_SKILL_CONSTANTS': lines(skills, 'public static final int ATTACK = 0,'),
        'ORIGINAL_SKILL_NAME': lines(skills, 'public static final String[] SKILL_NAME = {'),
        'ORIGINAL_CONTENT_API': '\n\n'.join(c.method(api, s) for s in API),
        'ORIGINAL_SCAN_QUEST': c.method(scanner, 'PluginType.QUEST ->'),
        'ORIGINAL_QUEUE_STRENGTH': c.method(script, 'enum class QueueStrength {'),
        'ORIGINAL_RANDOM_RANGE': c.method(random, 'public static final int random(int a, int b)'),
        'ORIGINAL_RANDOM_MAX': c.method(random, 'public static final int random(int maxValue)'),
        'ORIGINAL_HAZEEL_CONSTANTS': '\n        '.join(lines(hazeel, p) for p in ['const val HAZEEL_CULT_VARP', 'const val attrSewer', 'const val attrHazeel', 'const val attrCarnillean']),
        'ORIGINAL_NS_UTILS': '\n\n    '.join(c.method(nsutils, s) for s in ['fun hasPlacedFungus(player: Player): Boolean {', 'fun hasPlacedCard(player: Player): Boolean {', 'fun cleanupAttributes(player: Player){']),
    }


def libraries():
    """Pinned jars: this run directory first, then any other oracle's run directory, else downloaded from the pin's
    URL; each checked against its pin (size and SHA-256)."""
    found = []
    for name, lock_path in [('json-simple-1.1.1.jar', 'oracle/auth/json.lock.json'), ('ConstLib-1.4.28.jar', 'oracle/bank/constants.lock.json')]:
        lock = json.loads(c.read(ROOT / lock_path))
        valid = lambda data: len(data) == lock['size'] and hashlib.sha256(data).hexdigest() == lock['sha256']
        candidates = [RUN / name] + sorted((ROOT / 'runs').glob(f'*-oracle/{name}'))
        jar = next((p for p in candidates if p.is_file() and valid(p.read_bytes())), None)
        RUN.mkdir(parents=True, exist_ok=True)
        if jar is None:
            # No other oracle of this checkout (or CI shard) has fetched it: download the pinned artifact.
            with urllib.request.urlopen(lock['url'], timeout=60) as response:
                data = response.read(lock['size'] + 1)
            if not valid(data):
                raise RuntimeError(f'{name} differs from its pin')
            (RUN / name).write_bytes(data)
        elif jar != RUN / name:
            shutil.copyfile(jar, RUN / name)
        found.append(RUN / name)
    return found


def javap():
    return c.JAVA_HOME / 'bin' / ('javap.exe' if os.name == 'nt' else 'javap') if c.JAVA_HOME else 'javap'


def constants_match(classpath):
    """Components constants carry their value as their suffix; the Vars the quest table resolves are the jar's."""
    sources = ''.join(c.read(SERVER / name) for name in UNCHANGED)
    text = subprocess.run([str(javap()), '-cp', classpath, '-constants', 'org.rs09.consts.Components'], capture_output=True, check=True).stdout.decode()
    names = sorted(set(re.findall(r'Components\.([A-Z0-9_]+)', sources)))
    for name in names:
        found = re.search(r'int ' + name + r' = (-?\d+);', text)
        if found is None or found.group(1) != name.rsplit('_', 1)[1]:
            raise RuntimeError(f'Components.{name} differs from its suffix')
    text = subprocess.run([str(javap()), '-cp', classpath, '-constants', 'org.rs09.consts.Vars'], capture_output=True, check=True).stdout.decode()
    for name, value in VARS.items():
        found = re.search(r'int ' + name + r' = (-?\d+);', text)
        if found is None or int(found.group(1)) != value:
            raise RuntimeError(f'Vars.{name} is not {value}')
    return dict(Components=names, Vars=VARS)


def build():
    lock = json.loads(c.read(ROOT / 'upstream.lock.json'))
    for part in ['server', 'client']:
        reference = ROOT / 'reference' / part
        if c.run(['git', '-C', reference, 'rev-parse', 'HEAD']).stdout.decode().strip() != lock[part]['commit']:
            raise RuntimeError('Reference pin differs')
        c.run(['git', '-C', reference, 'diff', '--quiet', 'HEAD', '--'])
    RUN.mkdir(parents=True, exist_ok=True)
    jars = c.artifacts()
    stdlib = next(path for path in jars if path.name.startswith('kotlin-stdlib-'))
    libs = [stdlib, *libraries()]
    kotlin, java = [], []
    for name in UNCHANGED:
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
    c.read(HERE / 'adapters.py')
    c.read(HERE / 'cases.py')
    c.read(HERE / 'Support.java')
    c.read(ROOT / 'tools/port_quests.py')
    java.append(HERE / 'Support.java')
    classes = RUN / 'classes'
    if classes.exists():
        shutil.rmtree(classes)
    classes.mkdir()
    c.run(['java', '-Xmx768m', '-cp', os.pathsep.join(map(str, jars)), 'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler', '-no-stdlib', '-no-reflect',
           '-jvm-target', '11', '-nowarn', '-classpath', os.pathsep.join(map(str, libs)), '-d', classes, *kotlin, *java])
    classpath = os.pathsep.join(map(str, [classes, *libs]))
    c.run(['javac', '--release', '11', '-encoding', 'UTF-8', '-nowarn', '-XDignore.symbol.file', '-cp', classpath, '-d', classes, *java])
    checked = constants_match(os.pathsep.join(map(str, libs)))
    # Quest.finish's `new Random()` becomes `new Random(Support.nextSeed())` in the class file (the source is unchanged).
    embeddable = next(path for path in jars if path.name.startswith('kotlin-compiler-embeddable-'))
    tool = RUN / 'tool'
    if tool.exists():
        shutil.rmtree(tool)
    tool.mkdir()
    c.read(HERE / 'Rewrite.java')
    c.run(['javac', '--release', '11', '-nowarn', '-encoding', 'UTF-8', '-cp', embeddable, '-d', tool, HERE / 'Rewrite.java'])
    quest_class = classes / 'core/game/node/entity/player/link/quest/Quest.class'
    sites = int(c.run([str(java_bin()), '-cp', os.pathsep.join(map(str, [tool, embeddable])), 'Rewrite', quest_class]).stdout.decode().strip())
    if sites != 1:
        raise RuntimeError(f'Quest.class has {sites} new Random() sites, not 1')
    checked['redirectedCallSites'] = {'core.game.node.entity.player.link.quest.Quest': {'new Random()': sites}}
    # TearsOfGuthix.daysLeft's `System.currentTimeMillis()` becomes `Support.currentTimeMillis()` in its companion.
    tears_class = classes / 'content/region/misthalin/lumbridge/quest/tearsofguthix/TearsOfGuthix$Companion.class'
    sites = int(c.run([str(java_bin()), '-cp', os.pathsep.join(map(str, [tool, embeddable])), 'Rewrite', tears_class]).stdout.decode().strip())
    if sites != 1:
        raise RuntimeError(f'TearsOfGuthix$Companion.class has {sites} System.currentTimeMillis() sites, not 1')
    checked['redirectedCallSites']['content.region.misthalin.lumbridge.quest.tearsofguthix.TearsOfGuthix$Companion'] = {
        'System.currentTimeMillis()': sites}
    return lock, classpath, checked


def java_bin():
    return c.JAVA_HOME / 'bin' / ('java.exe' if os.name == 'nt' else 'java') if c.JAVA_HOME else 'java'


def execute(classpath, cases):
    payload = ''.join(json.dumps(case) + '\n' for case in cases).encode()
    result = subprocess.run([str(java_bin()), '-Xmx2g', '-Dfile.encoding=UTF-8', '-Duser.language=en', '-Duser.country=US', '-cp', classpath,
                             'oracle.Support'], input=payload, cwd=ROOT, capture_output=True, timeout=900)
    if result.returncode:
        raise RuntimeError(result.stderr.decode(errors='replace') + result.stdout.decode(errors='replace')[-2000:])
    rows = [json.loads(text) for text in result.stdout.splitlines() if text]
    if len(rows) != len(cases):
        raise RuntimeError(f'{len(rows)} results for {len(cases)} cases')
    return rows


def tables(classpath):
    result = subprocess.run([str(java_bin()), '-Dfile.encoding=UTF-8', '-cp', classpath, 'oracle.Support', '--tables'], cwd=ROOT, capture_output=True, timeout=300)
    if result.returncode:
        raise RuntimeError(result.stderr.decode(errors='replace'))
    return json.loads(result.stdout.decode('utf-8'))


EXPECTED = ('Null', 'Cast', 'Binding')


def generate(check):
    lock, classpath, checked = build()
    planned = list(corpus.cases())
    cases = [case for case, _ in planned]
    rows = execute(classpath, cases)
    # Second pass: in each marked operation every recorded call fails once in turn.
    failing = []
    for (case, sweep), row in zip(planned, rows):
        if sweep is None:
            continue
        for at in range(1, len(row['expected'][sweep]['events']) + 1):
            ops = [dict(op, failAt=at) if k == sweep else op for k, op in enumerate(case['ops'][:sweep + 1])]
            failing.append(dict(case, ops=ops))
    rows += execute(classpath, failing)
    cases += failing
    mistakes = {}
    for number, row in enumerate(rows):
        for op, step in zip(row['input']['ops'], row['expected']):
            error = step['error']
            if error is None:
                continue
            if error.startswith('Unexpected') or not (error in EXPECTED or error.startswith('Index: ') or error.startswith('IllegalState: ')):
                mistakes.setdefault(error, (number, op))
            elif error == 'Binding' and 'failAt' not in op:
                mistakes.setdefault(error, (number, op))
            elif error.startswith('IllegalState: case names') or error.startswith('IllegalState: unknown op'):
                mistakes.setdefault(error, (number, op))
    if mistakes:
        raise RuntimeError(f'unexpected outcomes (corpus or stand-in mistakes): {mistakes}')
    lines = [json.dumps(row, sort_keys=True, separators=(',', ':')) + '\n' for row in rows]
    data = ''.join(lines).encode()
    size = -(-len(lines) // SHARDS)
    shards = [''.join(lines[k * size:(k + 1) * size]).encode() for k in range(SHARDS)]
    names = [f'oracle-{k + 1}.jsonl' for k in range(SHARDS)]
    c.read(pathlib.Path(__file__))
    c.read(ROOT / 'oracle/login/generate.py')
    operations, events, errors = {}, {}, {}
    for row in rows:
        for op, step in zip(row['input']['ops'], row['expected']):
            operations[op['op']] = operations.get(op['op'], 0) + 1
            if step['error']:
                errors[step['error']] = errors.get(step['error'], 0) + 1
            for event in step['events']:
                events[event[0]] = events.get(event[0], 0) + 1
    coverage = dict(actions=sum(operations.values()), operations=dict(sorted(operations.items())), recordedCalls=sum(events.values()),
                    events=dict(sorted(events.items())), errors=dict(sorted(errors.items())), designedCases=len(planned),
                    failureCases=len(failing))
    for needed in corpus.NEEDED_EVENTS:
        if needed not in events:
            raise RuntimeError(f'the corpus never reaches {needed}')
    for needed in corpus.NEEDED_OPS:
        if needed not in operations:
            raise RuntimeError(f'the corpus never runs {needed}')
    provenance = dict(
        format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows), fixtureSha256=hashlib.sha256(data).hexdigest(),
        coverage=coverage, sourceHashAlgorithm='sha256, CR removed', kotlinCompiler='1.8.20', locale='en-US', unchanged=UNCHANGED,
        constantsJar=dict(lock='oracle/bank/constants.lock.json', checked=checked), tables=tables(classpath), scope=SCOPE)
    summary = (f'{len(rows)} original quest framework cases ({len(planned)} designed, {len(failing)} failure cases; '
               f'{coverage["actions"]} actions, {coverage["recordedCalls"]} recorded calls)')
    if check:
        if [(FIXTURES / name).read_bytes() for name in names] != shards or json.loads((FIXTURES / 'provenance.json').read_text(encoding='utf-8')) != provenance:
            raise RuntimeError('quest fixtures/provenance differ; inspect before regeneration')
        print(f'{summary} reproduced.')
    else:
        FIXTURES.mkdir(parents=True, exist_ok=True)
        for stale in FIXTURES.glob('oracle*.jsonl'):
            stale.unlink()
        for name, shard in zip(names, shards):
            (FIXTURES / name).write_bytes(shard)
        (FIXTURES / 'provenance.json').write_text(json.dumps(provenance, sort_keys=True, indent=2) + '\n', encoding='utf-8', newline='\n')
        print(f'Generated {summary}.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    generate(args.check)
