"""The whole-world dialogue census: every NPC id spawned anywhere or registered by a dialogue class, every dialogue
class of the pinned content, what each calls outside the dialogue library, and the porting plan that follows
(docs/dialogue-census.md).

    python tools/dialogue_census.py                 # regenerate docs/dialogue-census.{md,json}
    python tools/dialogue_census.py --check         # verify the committed output (CI)
    python tools/dialogue_census.py --refresh-cache # re-read NPC names/options/morphs from assets/cache

Inputs (all read-only):
- the pinned source, reference/server/Server/src/main (`cargo xtask bootstrap`): the census covers the dialogue
  classes under content/ and searches ids, listeners and openers across the whole tree;
- fixtures/npc-spawns/npc_spawns.json and fixtures/npc-definitions/npc_configs.json (the pinned start-up data);
- tools/dialogue_census_npcs.json: names, cache options and morph children of the ids the census needs, decoded from
  the pinned cache by `--refresh-cache` (needs assets/cache; CI has no cache, so the snapshot is committed);
- tools/content_scaffold.py: its call extractor and SHARED_SERVICES (the calls a shared service already answers);
- the ported set: each `pub const PORT` under crates/server/src/world/content. `--check` uses the set recorded in
  the committed JSON instead, so a port's PR does not have to regenerate the census (regenerate to refresh it).

Everything else (forms, ids, outside calls, gaps, waves) comes from the source by text rules, not a parse; the
Method section of docs/dialogue-census.md says what they miss.
"""
import argparse
import collections
import difflib
import hashlib
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))
import content_scaffold as scaffold  # noqa: E402

SRC = ROOT / 'reference/server/Server/src/main'
SPAWNS = ROOT / 'fixtures/npc-spawns/npc_spawns.json'
CONFIGS = ROOT / 'fixtures/npc-definitions/npc_configs.json'
SNAPSHOT = HERE / 'dialogue_census_npcs.json'
OUT_MD = ROOT / 'docs/dialogue-census.md'
OUT_JSON = ROOT / 'docs/dialogue-census.json'
CONTENT_RS = ROOT / 'crates/server/src/world/content'
MAX_NPC = 20000

FORMS = ['DialoguePlugin', 'DialogueFile', 'DialogueLabeller', 'DialogueBuilderFile']
# Classes ported outside the kit (no `PORT` const): class -> where.
PORTED_ELSEWHERE = {
    'content.global.handlers.npc.BankerDialogueLabellerFile': 'dialogue_dsl::banker (live)',
    'content.region.kandarin.quest.barbariantraining.OttoGodblessedDialogueFile': 'dialogue_dsl::otto (live)',
}
# Ports in flight (open PRs) when the census was last generated: left out of the waves. An entry that has landed
# is ported (its PORT) and this note no longer shows; remove it then.
IN_FLIGHT = {
    'content.global.dialogue.ManDialoguePlugin': 'Lumbridge wave A',
    'content.region.misthalin.lumbridge.dialogue.LumbridgeShopKeeperDialogue': 'Lumbridge wave A',
    'content.region.misthalin.lumbridge.dialogue.SethGroatsDialogue': 'Lumbridge wave A',
    'content.region.misthalin.lumbridge.dialogue.LumbridgeSwampArcher': 'Lumbridge wave B',
    'content.region.misthalin.lumbridge.dialogue.LumbridgeSwampMonk': 'Lumbridge wave B',
    'content.region.misthalin.lumbridge.dialogue.LumbridgeSwampWizard': 'Lumbridge wave B',
    'content.region.misthalin.lumbridge.dialogue.BarfyBill': 'Lumbridge wave C',
    'content.region.misthalin.lumbridge.quest.cooksassistant.MillieMillerDialogue': 'Lumbridge wave C',
    'content.region.misthalin.lumbridge.quest.cooksassistant.GillieGroatsDialogue': 'Lumbridge wave C',
}

# ---------------------------------------------------------------------------------------------------------------
# Outside calls. content_scaffold.outside_calls lists each call or property chain that may leave the dialogue
# library; each is normalized (arguments dropped, Kotlin property reads as getters) and classified by the first rule
# that matches: a shared service the kit and the live world answer today (`live`), the dialogue library itself (not
# an outside call), or a group: the shared service or system it needs. A call of an unknown member of a content class
# is `content:<Class>` (or `quests` for a class in a quest folder); anything else unmatched is `unclassified`.

# Answered today beyond content_scaffold.SHARED_SERVICES (the dialogue hosts as bound in world/live; Kotlin property
# forms of the scaffold's Java patterns): normalized pattern -> service.
LIVE_EXTRA = [
    (r'player\.sendMessage(\(\))?', 'dialogue::Host::send_message'),
    (r'player\.setAttribute(\(\))?', 'dialogue::Host::set_attribute'),
    (r'npc\.getShownNPC(\(\))?', 'dialogue::Host::shown_npc'),
    (r'player\.getLocation(\(\))?(\.(getX|getY|getZ)\(\)|\.(x|y|z))?', 'dialogue_dsl::Host::location'),
    (r'GameWorld\.getSettings\(\)\.getName\(\)|settings\.name', 'content::Services::settings_name'),
]

# The dialogue library and plain values: not outside calls.
LIBRARY = [
    # (value reads of a local: a lambda parameter or loop variable, `it.id`, `item.getAmount()`)
    r'(it|n|i|c|l|e|item|node|event|style|slice|plank|book|star|entry|def|option|product|obj|scenery|target|'
    r'used|with|other|loc|location|spot|reward|data|task|type|set|pair|key|value|name)\.(get\w*\(\)|id|amount|name|'
    r'item|itemId|level|cost|price|materials|craftingLevel|x|y|z)(\.|$)',
    r'(b\d*|branch\d*|optionBuilder\d*|optionsBuilder\d*|returnJoin\d*|continuePath\d*|builder\d*|topic|path|opts|option|df)(\.|$)',
    r'(core\.game\.dialogue\.)?(FacialExpression|ChatAnim|Topic|IfTopic|DialogueOption|DialogueBuilder)\b',
    r'core\.game\.dialogue\.',
    r'(interpreter|player\.getDialogueInterpreter\(\)|dialogueInterpreter)\.',
    r'DialogueInterpreter\.',
    r'(player|npc)\.getDialogueInterpreter\(\)$',
    r'args(\.|$)',
    r'(super|this)\.',
    r'(constructor|init|getIds|newInstance|handle|npc|player|playerl|npcl|linel|line|iteml|item|item2|options|'
    r'option|option_playerl|optionIf|goto|exec|label|loadLabel|end|endWith|stage|placeholder|onValue|onPredicate|'
    r'onQuestStages|manual|input|afterClose|abandonFile|getStage|setStage|sendDialogue|sendDialogues|loadFile|'
    r'sendNormalDialogue|sendOptions|sendChoices|showTopics|splitLines|addOption|betweenStage|dialogue|'
    r'sendDialogueLines|npcId|buttonId|optInput|optButton|interpreter|close|finish|next|increment|'
    r'assignToIds|addConversation|create|defaultTalk|dialogueInitialTalk)\(\)$',
    r'[A-Z]\w*(\.[A-Z][A-Z0-9_]*)+$',
    r'(Math|Integer|String|Character|Arrays|Collections|Objects|Double|Long|Boolean|StringBuilder|Pattern|'
    r'Locale|TextUtils|StringUtils|Util)\.',
    r'(listOf|mutableListOf|arrayListOf|mapOf|hashMapOf|setOf|arrayOf|intArrayOf|doubleArrayOf|minOf|maxOf|min|max|'
    r'ceil|floor|repeat|print|println|format|require|check|error|lazy|emptyList|toString|equals|hashCode|'
    r'colorize|plusS|until|downTo|step|withIndex|let|run|also|apply|takeIf|with|when|forEach|map|abs|'
    r'listOfNotNull|mutableMapOf|mutableSetOf|emptyArray|ordinal|values|valueOf)\(\)$',
    r'\w+\.(toString|equals|hashCode|length|size|toLowerCase|lowercase|toUpperCase|uppercase|toIntArray|'
    r'toTypedArray|replace|format|first|last|forEach|map|filter|any|all|none|isEmpty|isNotEmpty|indices|ordinal|'
    r'values|valueOf|copyOfRange|trim|split|startsWith|endsWith|substring|append|joinToString|random|shuffled|'
    r'toInt|toDouble|plus|minus|key|value|second|class|java|simpleName|javaClass|withIndex|count|sum|sortedBy|'
    r'firstOrNull|getOrNull|contains|indexOf|charAt|capitalize|lowercase|entries|keys|getOrDefault|getOrPut|'
    r'remove|put|add|get|set|clear|addAll|removeAll|containsKey|ifEmpty|orEmpty|isBlank|isNotBlank|let|also|'
    r'apply|takeIf|run)(\(\))?$',
    r'(Location\.create|Location|Item|Animation|Graphics|Component|Pair|Triple|ZoneBorders)\(\)$',
    r'[A-Z][A-Z0-9_]*\.(getId\(\)|getAmount\(\)|id|amount|getName\(\)|name)$',   # Item constants: COINS.getId()
    r'\w+(\.\w+)*\.values\(\)\.(length|size|count)',
    r'e\.printStackTrace\(\)',
    r'[A-Z][A-Z0-9_]*\.(getId\(\)|getAmount\(\)|id|amount|getName\(\)|name)$',   # Item constants: COINS.getId()
    r'\w+(\.\w+)*\.values\(\)\.(length|size|count)',
    r'e\.printStackTrace\(\)',
]

# Groups: (pattern over the normalized call, group). First match wins.
GROUPS = [
    (r'^(sendItemDialogue|sendNPCDialogue|sendPlayerDialogue|sendDoubleItemDialogue|sendDialogueOptions|'
     r'sendInputDialogue|openDialogue|closeDialogue|sendPlainMessage|sendSkillDialogue|sendInputDialogue|'
     r'sendItemSelect|dialogue)\(\)$', 'dialogue-api'),
    (r'(?i)quest|syncronizeTab|Arc\(\)$|^hasRequirements?\(\)|\bgetPoints\(\)', 'quests'),
    (r'AchievementDiary|[Dd]iary|finishTask|hasCompletedTask|hasCompletedLevel|canClaimLevelRewards|'
     r'canReplaceReward|flagRewarded|grantReplacement|hasClaimedLevelRewards|updateTask', 'diaries'),
    (r'openShop|openNpcShop|openFor\(\)|Shops\.|getNPCItemStock|addNPCItemAmount|ShopKeeper|\bShop\b', 'shops'),
    (r'(?i)farm|(?<!dis)patch|isGrown|plantable|weed|gardener|compost|leprechaun', 'farming'),
    (r'Skillcape|isMaster\(\)|getCape', 'skillcapes'),
    (r'(?i)secondarybank|openBankAccount|openBankPin|toggleBankAccount|grandexchange|GEGuidePrice|'
     r'collectionbox', 'bank-and-ge'),
    (r'(?i)ironman', 'ironman'),
    (r'(?i)familiar|\bhasPet\b|summoning', 'familiars'),
    (r'(?i)slayer|getAssignment', 'slayer'),
    (r'(?i)\bjobs?\b|hasJob|jobAmount|jobOriginalAmount|hasReachedJobLimit|JobManager', 'jobs'),
    (r'AntiMacro|terminateEventNpc|RandomEvent|returnPlayer|eventComplete|rollEventLoot', 'random-events'),
    (r'(?i)house|servant|buildRoom|getRooms|construction|getDecorationIndex|isRoof|getExits|setRotation|'
     r'getAvailableRotations|isInDungeon', 'construction'),
    (r'(?i)emote', 'emotes'),
    (r'(?i)spellbook', 'spellbooks'),
    (r'(?i)tutorial', 'tutorial-island'),
    (r'(?i)cutscene|camera|ActivityManager|startGame|joinLobby|enterPlane|registerRegion|setRegionBase|'
     r'DynamicRegion|getBase\(\)', 'cutscenes-and-activities'),
    (r'ClassScanner|definePlugin|addHandler|setDest|getHandlers\(\)|^on\(\)$|onUseWith', 'plugin-registration'),
    (r'GroundItemManager|GroundItem\b', 'ground-items'),
    (r'(?i)hinticon', 'hint-icons'),
    (r'(?i)jingle|audio|music|sound', 'audio'),
    (r'getInventory|getBank|getEquipment|inInventory|removeItem|addItem|addItemOrDrop|amountInInventory|'
     r'hasAnItem|hasItem|inEquipment|anyInEquipment|allInEquipment|inBank|freeSlots|hasSpaceFor|containItems|'
     r'containsItem|amountInBank|inEquipmentOrInventory|replaceSlot|itemCount|dumpContainer|^Container\.|'
     r'containsAtLeastOneItem|wearing|isHandsFree|getSlot\(\)|swap|\.inventory\b|\.bank\b|\.equipment\b',
     'containers'),
    (r'(?i)attribute', 'attributes'),
    (r'(?i)varbit|varp|setConfig|sendConfig', 'varps'),
    (r'(?i)animat', 'animations'),
    (r'(?i)graphic|spawnProjectile|visualize|projectile', 'graphics'),
    (r'sendChat\(\)', 'chat'),
    (r'(?i)sendMessages?\(\)|sendPlaneMessage|^debug\(\)|sendNews|getPacketDispatch', 'messages'),
    (r'openInterface|getInterfaceManager|closeInterface|openOverlay|closeOverlay|setComponentVisibility|'
     r'sendString|setInterfaceText|sendItemZoomOnInterface|openChatbox|openTab|restoreTabs|openComponent|'
     r'sendInterfaceConfig|openBook|^Component\.|setViewedTab|PacketRepository|sendItemOnInterface|runcs2|'
     r'sendModelOnInterface|closeTabs|openSingleTab|sendAnimationOnInterface', 'interfaces'),
    (r'getSkills|getStatLevel|hasLevelStat|hasLevelDyn|getDynLevel|getStaticLevel|addExperience|rewardXP|'
     r'hasLevel|experienceMultiplier|currentCombatLevel|getTotalLevel|^Skills\.|getLevel\(\)', 'skills'),
    (r'RandomFunction|nextInt|shuffle|^roll\(\)|random\(\)|RANDOM', 'random'),
    (r'(?i)teleport|sail|seaslugBoatTravel|keldagrim|sendToLumbridge|sendToMines|travel|charter|canoe|carpet|'
     r'glider|balloon', 'teleports-and-travel'),
    (r'^npc\.|NPC\.create|^NPC\(\)', 'npc-control'),
    (r'findNPC|findLocalNPC|findNearbyNPC|RegionManager|getLocalNPCs|getNpc\(\)|getScenery|getObject|'
     r'SceneryBuilder|Repository\.|getNPCS|addScenery|replaceScenery|getRegionId|isInRegion|getRegion|'
     r'withinDistance|inBorders|insideBorder|surroundingTiles|getSpawnLocation|^Scenery\(\)', 'world-queries'),
    (r'forceWalk|\bwalk\(\)|moveStep|Pathfinder|getWalkingQueue|setLocation|faceLocation|\bface\(\)|'
     r'faceTemporary|handleAutowalkDoor|autowalkFence|handleMuseumDoor|DoorActionHandler|forceMove|'
     r'setDirection|getDestination', 'movement'),
    (r'getPulser|Pulser|submit|queueScript|delayScript|stopExecuting|runTask|submitWorldPulse|'
     r'submitIndividualPulse|getPulseManager|\bPulse\b|keepRunning', 'pulses-and-scripts'),
    (r'\block\(\)|\bunlock\(\)|lockInteractions|lockMovement|unlockMovement|unlockInteractions|getLocks', 'locks'),
    (r'(?i)attack|manualHit|getCombatPulse|inCombat|lifepoints|\bheal\(\)|impact|hitsplat|hitpoints', 'combat'),
    (r'getLocation|\blocation\b|getX\(\)|getY\(\)|getZ\(\)|transform\(\)', 'location'),
    (r'currentTimeMillis|^System\.|TimeUnit|Executors|ScheduledExecutor|toMinutes|toMillis|getTicks|'
     r'GameWorld\.(getTicks|ticks)', 'clock'),
    (r'ItemDefinition|NPCDefinition|SceneryDefinition|forId\(\)|getDefinition|getName\(\)|getItemName|'
     r'getProduct|getCost|getItemId', 'definitions'),
    (r'GameWorld\.|ServerConstants|getSettings', 'server-settings'),
    (r'getSavedData|getGlobalData|getActivityData|getStrongHoldRewards|getTutorClaim', 'saved-data'),
    (r'getUsername|formatDisplayName|isStaff|getRights|isMale|getAppearance|setGender|getGender', 'player-identity'),
    (r'(?i)clan|getMail|friend|getCommunication', 'social'),
]

# Groups the porting plan treats as the same missing piece (ContentAPI calls are bound live by common-verbs).
GROUP_NOTES = {
    'containers': 'inventory/bank/equipment reads and changes (ContentAPI inInventory/addItem/removeItem/...; '
                  'the Java getInventory() chains beyond the tutors\' five)',
    'attributes': 'player attribute reads and writes beyond dialogue::Host::set_attribute',
    'quests': 'quest stage/start/finish/requirements (world/quests, #96)',
    'dialogue-api': 'ContentAPI dialogue helpers (sendItemDialogue, sendNPCDialogue, openDialogue, ...)',
    'shops': 'opening a shop other than through npc.openShop (openNpcShop, Shops.openFor)',
    'diaries': 'achievement diary tasks and rewards',
    'messages': 'ContentAPI sendMessage and other messages beyond the dialogue host\'s',
    'npc-control': 'the talking NPC\'s own state: animate, face, attack, transform, clear, walk',
    'world-queries': 'finding NPCs/scenery, regions and borders',
    'pulses-and-scripts': 'pulses and queued scripts (GameWorld.Pulser, queueScript, delayScript)',
    'location': 'location reads beyond player.getLocation()',
    'interfaces': 'opening/closing interfaces, overlays, component text',
    'plugin-registration': 'a dialogue registering listeners or plugins itself',
    'unclassified': 'members no rule recognizes yet (listed per class; add a rule)',
    'skillcapes': 'Skillcape.purchase/isMaster and trimming (Harlan\'s purchase is a named refusal today)',
    'teleports-and-travel': 'teleports, ships, carpets, gliders and other travel helpers',
    'bank-and-ge': 'secondary bank accounts, PIN settings, the GE collection box and guide prices',
    'familiars': 'the familiar manager and pets',
    'animations': 'player animations (Animation, animate) beyond the dialogue\'s chat heads',
    'graphics': 'graphics and projectiles (sendGraphics, visualize)',
    'varps': 'varp and varbit reads and writes',
    'chat': 'overhead chat (npc.sendChat, player.sendChat)',
    'locks': 'player locks (lock, unlock, lockInteractions)',
    'skills': 'skill levels and experience beyond the tutors\' getLevel/getStaticLevel/getMasteredSkills',
    'movement': 'walking, facing and forced movement of the player',
    'saved-data': 'saved activity/global data (getSavedData, getGlobalData)',
    'player-identity': 'username, rights, gender and appearance',
    'ground-items': 'ground items (GroundItemManager)',
    'cutscenes-and-activities': 'cutscenes, the camera, ActivityManager and minigame lobbies',
    'construction': 'player-owned houses: rooms, servants, building',
    'emotes': 'emote unlocks',
    'audio': 'music, jingles and sounds',
    'definitions': 'item/NPC/scenery definitions and product tables read for their values',
    'combat': 'attacks, hits and lifepoints',
    'tutorial-island': 'Tutorial Island stages',
    'random-events': 'random events (AntiMacro)',
    'clock': 'the system clock and tick counts',
    'random': 'random draws other than RandomFunction.random (the shared one)',
    'ironman': 'ironman modes and restrictions',
    'hint-icons': 'hint icons',
    'server-settings': 'server settings other than the name',
    'spellbooks': 'switching spellbooks',
    'farming': 'farming patches, gardeners and tool stores',
    'jobs': 'the jobs (Work-for) system',
    'slayer': 'slayer tasks and masters',
    'social': 'clans, mail and friends',
}

def blank(text, kotlin=False):
    """The text with comments and string/char contents replaced by spaces (newlines kept): offsets stay those of the
    original text, so structure is read from the blank text and literals from the original at the same offsets.
    In Kotlin a `${...}` template inside a string is code and is kept (its own strings blanked in turn)."""
    out = list(text)
    n = len(text)

    def wipe(a, b):
        for k in range(a, b):
            if out[k] != '\n':
                out[k] = ' '

    def code(i, until_brace):
        depth = 0
        while i < n:
            ch = text[i]
            if text.startswith('//', i):
                j = text.find('\n', i)
                j = n if j < 0 else j
                wipe(i, j)
                i = j
            elif text.startswith('/*', i):
                j = text.find('*/', i + 2)
                j = n if j < 0 else j + 2
                wipe(i, j)
                i = j
            elif text.startswith('"""', i):
                j = text.find('"""', i + 3)
                j = n if j < 0 else j + 3
                wipe(i + 1, j - 1)
                i = j
            elif ch == '"':
                i = string(i + 1)
            elif ch == "'":
                j = i + 1
                while j < n and text[j] != "'" and text[j] != '\n':
                    j += 2 if text[j] == '\\' else 1
                wipe(i + 1, min(j, n))
                i = j + 1
            elif until_brace and ch == '{':
                depth += 1
                i += 1
            elif until_brace and ch == '}':
                if depth == 0:
                    return i + 1
                depth -= 1
                i += 1
            else:
                i += 1
        return i

    def string(i):
        while i < n and text[i] != '"' and text[i] != '\n':
            if text[i] == '\\':
                wipe(i, min(i + 2, n))
                i += 2
            elif kotlin and text.startswith('${', i):
                i = code(i + 2, True)
            else:
                wipe(i, i + 1)
                i += 1
        return i + 1

    code(0, False)
    return ''.join(out)


def read(path):
    return path.read_text(encoding='utf-8', errors='replace')


def sha(path):
    return hashlib.sha256(path.read_bytes().replace(b'\r', b'')).hexdigest()


# ---------------------------------------------------------------------------------------------------------------
# Source model

DECL = re.compile(r'\b(class|object|interface)\s+(\w+)\s*(?:<[^>{]*>)?\s*'
                  r'(?:(?:private|internal|public|protected)?\s*(?:constructor\s*)?\((?:[^()]|\([^()]*\))*\))?\s*'
                  r'(?::\s*([\w.]+)|extends\s+([\w.]+))?')


class Source:
    def __init__(self):
        self.raw, self.code, self.package = {}, {}, {}
        self.decls = collections.defaultdict(list)  # simple name -> [(rel, superclass, start)]
        paths = list(SRC.rglob('*.kt')) + list(SRC.rglob('*.java'))
        for path in sorted(paths, key=lambda p: p.relative_to(SRC).as_posix()):  # the same order on every OS
            rel = path.relative_to(SRC).as_posix()
            raw = read(path)
            code = blank(raw, kotlin=rel.endswith(".kt"))
            self.raw[rel], self.code[rel] = raw, code
            pkg = re.search(r'(?m)^\s*package\s+([\w.]+)', code)
            self.package[rel] = pkg.group(1) if pkg else ''
            for m in DECL.finditer(code):
                sup = (m.group(3) or m.group(4) or '').split('.')[-1]
                self.decls[m.group(2)].append((rel, sup, m.start()))
        self.form = {f: f for f in FORMS}
        changed = True
        while changed:
            changed = False
            for name, decls in self.decls.items():
                if name not in self.form and any(sup in self.form for _, sup, _ in decls):
                    self.form[name] = next(self.form[sup] for _, sup, _ in decls if sup in self.form)
                    changed = True

    def body(self, rel, start):
        """(start, end) of the declaration's body braces, or None for a declaration without a body."""
        code = self.code[rel]
        brace = code.find('{', start)
        if brace < 0 or re.search(r'\b(class|object|fun|val|var|void|public|private)\b', code[start + 6:brace]) \
                and code[start:brace].count('\n') > 2:
            return None
        end = brace + len(scaffold.balanced(code, brace))
        return brace, end

    def owner_file(self, name):
        decls = self.decls.get(name, [])
        return decls[0][0] if decls else None


# ---------------------------------------------------------------------------------------------------------------
# Ids

NPC_CONST = re.compile(r'\bNPCs\.([A-Z0-9_]+?_(\d+))\b')
SKIP_IDENTS = {'NPCs', 'IntType', 'NPC', 'intArrayOf', 'arrayOf', 'listOf', 'int', 'new', 'return', 'it', 'player',
               'npc', 'node', 'true', 'false', 'null', 'Integer', 'toIntArray', 'Quests', 'Items', 'IntArray',
               'Int', 'this', 'super', 'get', 'ids', 'map', 'toTypedArray', 'plus', 'Array', 'emptyArray', 'values',
               'id', 'until', 'rangeTo', 'flatMap', 'arrayListOf', 'class', 'java', 'option', 'options'}


def resolve_ids(src, rel, expr, depth=0, seen=None):
    """The NPC ids an expression names: NPCs.X_n constants, numeric literals, and identifiers whose initializer (in
    this file, or for Owner.FIELD the owner's file) names ids; `a..b` ranges expand. Depth-bounded."""
    seen = set() if seen is None else seen
    ids = [int(m.group(2)) for m in NPC_CONST.finditer(expr)]
    rest = NPC_CONST.sub(' ', expr)
    for a, b in re.findall(r'(?<![\w.])(\d{1,5})\s*\.\.\s*(\d{1,5})(?![\w.])', rest):
        ids += list(range(int(a), int(b) + 1)) if 0 <= int(b) - int(a) < 400 else []
    rest = re.sub(r'(\d{1,5})\s*\.\.\s*(\d{1,5})', ' ', rest)
    ids += [int(v) for v in re.findall(r'(?<![\w.])(\d{1,5})(?![\w.])', rest)]
    if depth > 3:
        return ids
    for owner, name in re.findall(r'(?<![\w.])(?:([A-Z]\w*)\.)?([A-Za-z_]\w*)\b(?!\s*\()', rest):
        if name in SKIP_IDENTS or (owner and owner in SKIP_IDENTS) or (owner, name) in seen:
            continue
        seen.add((owner, name))
        where = src.owner_file(owner) if owner else rel
        if not where:
            continue
        init = initializer(src.code[where], name)
        if init:
            ids += resolve_ids(src, where, init, depth + 1, seen)
    return ids


def initializer(code, name):
    """The initializer of `name` (Kotlin val/var/const val, Java field or local), up to the end of its expression."""
    m = re.search(r'(?:\bval|\bvar|\]|\bint|\bInteger|>|IntArray|\bList)\s+' + re.escape(name) +
                  r'\b\s*(?::\s*[\w<>?, ]+)?\s*=\s*', code)
    if not m:
        return None
    start, depth, i = m.end(), 0, m.end()
    while i < len(code):
        ch = code[i]
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            if depth == 0:
                break
            depth -= 1
        elif depth == 0 and ch in ';\n':
            if ch == ';' or not code[i + 1:].lstrip().startswith(('.', '+', ',', '?', ':')):
                if code[:i].rstrip()[-1:] not in ',(+=':
                    break
        i += 1
    return code[start:i]


def get_ids_expr(body):
    head = re.search(r'getIds\s*\(\s*\)[^{=;]*([{=])', body)
    if not head:
        return None
    if head.group(1) == '{':
        return scaffold.balanced(body, head.end(1) - 1)
    call = re.compile(r'\s*[\w.]*\s*\(').match(body, head.end(1))
    return scaffold.balanced(body, call.end() - 1) if call else body[head.end(1):body.find('\n', head.end(1))]


# ---------------------------------------------------------------------------------------------------------------
# Calls

GETTERS = (r'inventory|bank|equipment|packetDispatch|skills|achievementDiaryManager|questRepository|'
           r'interfaceManager|dialogueInterpreter|savedData|properties|ironmanManager|familiarManager|emoteManager|'
           r'location|settings|pulseManager|globalData|attributes|walkingQueue|appearance|details|'
           r'communication|houseManager|bankPinManager|slayer|musicPlayer|hintIconManager|configManager|varpManager')


def kotlin_getters(call):
    """player.inventory.add(...) -> player.getInventory().add(...) for player/npc/GameWorld chains (Kotlin property
    reads of the original's getters), so one pattern covers both languages."""
    if not call.startswith(('player.', 'npc.', 'GameWorld.')):
        return call
    return re.sub(r'\.(' + GETTERS + r')(?=\.|$)', lambda m: '.get' + m.group(1)[0].upper() + m.group(1)[1:] + '()',
                  call)


def own_helper(key, helpers):
    """An unqualified call of a function the class's own file declares (a Kotlin top-level helper, a method of the
    enclosing listener): the content's own code, not a service. Its body is not followed."""
    m = re.fullmatch(r'([a-z]\w*)\(\)', key)
    return bool(m) and m.group(1) in helpers


def normalize(call):
    c = re.sub(r'\s+', '', call).replace('?.', '.').replace('!!', '')
    while True:
        n = re.sub(r'\([^()]*\)', '()', c)
        if n == c:
            break
        c = n
    return kotlin_getters(c)


class Classifier:
    def __init__(self, src, quest_classes):
        self.src = src
        self.shared = [(re.compile(p), s) for p, s in scaffold.SHARED_SERVICES.items()]
        self.live = [(re.compile(p), s) for p, s in LIVE_EXTRA]
        self.library = [re.compile(p) for p in LIBRARY]
        self.groups = [(re.compile(p), g) for p, g in GROUPS]
        self.quest_classes = quest_classes
        self.helpers = set()

    def classify(self, call):
        if 'onQuestStages' in call:
            return normalize(call), 'quests', None
        """(normalized call, group, service): group None = the dialogue library (not an outside call); service None
        = nothing answers it today."""
        flat = re.sub(r'\s+', '', call)
        key = normalize(call)
        javaish = kotlin_getters(flat.replace('?.', '.').replace('!!', ''))
        forms = [flat, javaish] + ([flat + '()', javaish + '()'] if re.search(r'\w$', flat) else [])
        for pattern, service in self.shared:
            if any(pattern.fullmatch(f) for f in forms):
                return key, self.group_of(key), service
        for pattern, service in self.live:
            if pattern.fullmatch(key):
                return key, self.group_of(key), service
        if any(p.match(key) for p in self.library) or own_helper(key, self.helpers):
            return key, None, None
        return key, self.group_of(key), None

    def group_of(self, key):
        owner = re.match(r'[\w]+', key).group(0) if re.match(r'\w', key) else ''
        if owner in self.quest_classes:
            return 'quests'
        for pattern, group in self.groups:
            if pattern.search(key) or pattern.search(key + '()'):
                return group
        where = self.src.owner_file(owner) if owner[:1].isupper() else None
        if where and where.startswith('content/'):
            return 'quests' if '/quest/' in where else 'content:' + owner
        return 'unclassified'


# ---------------------------------------------------------------------------------------------------------------
# The census

def area_of_rel(rel):
    """The source folder's area: kingdom/area under content/region, else content's first folder (minigames and
    activities by name)."""
    parts = rel.split('/')
    if parts[:2] == ['content', 'region'] and len(parts) > 4:
        return f'{parts[2]}/{parts[3]}'
    if parts[0] == 'content' and len(parts) > 3 and parts[1] in ('minigame', 'activity'):
        return f'{parts[1]}/{parts[2]}'
    if parts[0] == 'content' and len(parts) > 3 and parts[1] == 'global' and parts[2] in ('activity', 'skill', 'ame'):
        return f'global/{parts[2]}/{parts[3]}' if len(parts) > 4 else f'global/{parts[2]}'
    if parts[0] == 'content' and len(parts) > 2:
        return parts[1]
    return parts[0]


def region_of(x, y):
    return (x >> 6) << 8 | (y >> 6)


def load_spawns():
    spawns = collections.defaultdict(list)
    for row in json.loads(read(SPAWNS)):
        for m in re.findall(r'\{(-?\d+),(-?\d+),(-?\d+),', row['loc_data']):
            spawns[int(row['npc_id'])].append(tuple(int(v) for v in m))
    return spawns


def load_names():
    return {int(r['id']): (r.get('name') or '') for r in json.loads(read(CONFIGS))}


def ported_from_tree():
    ported = {}
    for path in sorted(CONTENT_RS.rglob('*.rs')):
        for m in re.finditer(r'pub const PORT: content::Port = content::Port \{(.*?)\};', read(path), re.S):
            cls = re.search(r'class:\s*"([^"]+)"', m.group(1)).group(1)
            live = re.search(r'live:\s*(true|false)', m.group(1)).group(1) == 'true'
            module = path.relative_to(CONTENT_RS).with_suffix('').as_posix().replace('/', '::')
            ported[cls] = f'kit: content::{module}' + ('' if live else ' (not live)')
    for cls, where in PORTED_ELSEWHERE.items():
        ported.setdefault(cls, where)
    return dict(sorted(ported.items()))


class Census:
    def __init__(self, ported):
        self.ported = ported
        src = self.src = Source()
        self.quest_classes = {}
        for name, decls in src.decls.items():
            for rel, sup, start in decls:
                if sup == 'Quest' and rel.startswith('content/'):
                    m = re.search(r'Quest\s*\(\s*Quests\.(\w+)', src.code[rel][start:start + 600])
                    self.quest_classes[name] = m.group(1) if m else ''
        raw_quests = src.raw['content/data/Quests.kt']
        self.quest_by_title = {m.group(2): m.group(1) for m in re.finditer(r'\b([A-Z0-9_]+)\("([^"]+)"\)', raw_quests)}
        self.classifier = Classifier(src, self.quest_classes)
        self.find_classes()
        self.find_registrations()
        self.find_calls()
        self.decide()

    # --- every dialogue class under content/
    def find_classes(self):
        src = self.src
        self.classes = {}
        for name, decls in src.decls.items():
            if name not in src.form or name in FORMS:
                continue
            for rel, sup, start in decls:
                if sup not in src.form or not rel.startswith('content/'):
                    continue
                span = src.body(rel, start)
                head = src.code[rel][max(0, start - 300):start]
                initializable = bool(re.search(r'@Initializable[\s\w]*$', head))
                fq = f'{src.package[rel]}.{name}'
                if fq in self.classes:
                    continue
                self.classes[fq] = dict(cls=fq, name=name, file=rel, form=src.form[name], extends=sup, span=span,
                                        initializable=initializable, area=area_of_rel(rel), ids=set(),
                                        talk_ids=set(), openers=set(), uses_args=False,
                                        creates=set())
        self.by_name = collections.defaultdict(list)
        for c in self.classes.values():
            self.by_name[c['name']].append(c)
        # the class's own text: its body without the bodies of other dialogue classes nested in it
        for c in self.classes.values():
            if not c['span']:
                c['text'] = ''
                continue
            a, b = c['span']
            text = src.code[c['file']][a:b]
            for d in self.classes.values():
                if d is not c and d['file'] == c['file'] and d['span'] and a < d['span'][0] and d['span'][1] <= b:
                    da, db = d['span']
                    text = text[:da - a] + ' ' * (db - da) + text[db - a:]
            c['text'] = text

    # --- ids: getIds, talk-to listeners, option handlers, openers
    def find_registrations(self):
        src = self.src
        names = sorted({c['name'] for c in self.classes.values()}, key=len, reverse=True)
        self.name_re = re.compile(r'(?<![\w.])(?:new\s+)?(' + '|'.join(names) + r')\s*(?:<[^>()]*>)?\s*\(')
        # plugins another plugin registers: ClassScanner.definePlugin(s)(new X(), ...), as the scan would
        for rel, code in src.code.items():
            for m in re.finditer(r'\bdefinePlugins?\s*\(', code):
                for n in self.name_re.finditer(scaffold.balanced(code, m.end() - 1)):
                    for c in self.resolve(n.group(1), rel):
                        if c['form'] == 'DialoguePlugin' and not c['initializable']:
                            c['initializable'] = True
                            c['openers'].add(f'registered by definePlugin in {rel}')
        for c in self.classes.values():
            if c['form'] != 'DialoguePlugin':
                continue
            expr = get_ids_expr(c['text'])
            if expr is not None:
                c['ids'].update(i for i in resolve_ids(src, c['file'], expr) if 0 <= i < MAX_NPC)
                if c['initializable'] and c['ids']:
                    c['talk_ids'].update(c['ids'])
                    c['openers'].add('class scan (getIds)' if not any(o.startswith('registered by') for o in
                                                                      c['openers']) else 'getIds')
            if re.search(r'args\s*\[\s*[1-9]\s*\]|args\.(size|length)\s*(>|>=|==|<|<=|!=)\s*[1-9]|'
                         r'args\.getOrNull\(\s*[1-9]|args\.size\s*>\s*1', c['text']):
                c['uses_args'] = True
        self.option_handlers = collections.defaultdict(set)   # id -> {(option, file)}
        self.talk_listeners = []                              # (file, ids, opened classes, keys)
        self.opened_with_args = collections.defaultdict(set)  # key -> files
        for rel, code in src.code.items():
            raw = src.raw[rel]
            for m in re.finditer(r'(?<![\w.])on\s*\(', code):
                call = scaffold.balanced(code, m.end() - 1)
                if 'IntType.NPC' not in call:
                    continue
                at = call.index('IntType.NPC')
                ids = [i for i in resolve_ids(src, rel, call[1:at]) if 0 <= i < MAX_NPC]
                options = [o.lower() for o in re.findall(r'"([^"]*)"', raw[m.end() - 1 + at:m.end() - 1 + len(call)])]
                after = m.end() - 1 + len(call)
                lam_at = code.find('{', after, after + 80)
                lam = scaffold.balanced(code, lam_at) if lam_at >= 0 else ''
                for option in options:
                    for i in ids:
                        self.option_handlers[i].add((option, rel))
                if 'talk-to' in options:
                    self.add_talk_listener(rel, ids, lam)
            for m in re.finditer(r'forId\s*\(([^()]*)\)\s*\.\s*getHandlers\s*\(\s*\)\s*\.\s*put\s*\(', code):
                prefix = code[max(0, m.start() - 30):m.start()]
                if 'Item' in prefix or 'Scenery' in prefix or 'Object' in prefix:
                    continue
                option = re.match(r'\s*"option:([^"]*)"', raw[m.end():m.end() + 80])
                if not option:
                    continue
                ids = [i for i in resolve_ids(src, rel, m.group(1)) if 0 <= i < MAX_NPC]
                for i in ids:
                    self.option_handlers[i].add((option.group(1).lower(), rel))
                if option.group(1).lower() == 'talk-to':
                    self.talk_listeners.append((rel, ids, [], []))
            for m in re.finditer(r'(?:getDialogueInterpreter\s*\(\s*\)|dialogueInterpreter|interpreter)\s*\.\s*'
                                 r'open\s*\(', code):
                call = scaffold.balanced(code, m.end() - 1)[1:-1]
                parts = split_args(call)
                npc_arg = r'\s*(npc|node|n|it|target|\w*[Nn]pc\w*|.*as\s+NPC.*|.*NPC\s*\(.*|.*asNpc\(\).*|this\.npc)\s*'
                if len(parts) >= 2 and '(' not in parts[0] and not (
                        len(parts) == 2 and re.fullmatch(npc_arg, parts[1], re.S)):
                    for k in resolve_ids(src, rel, parts[0]):
                        self.opened_with_args[k].add(rel)
        for c in self.classes.values():
            if c['form'] == 'DialoguePlugin' and c['initializable']:
                for k in c['ids']:
                    for rel in self.opened_with_args.get(k, ()):
                        if rel != c['file']:
                            c['openers'].add(f'opened with arguments by {rel}')
                            c['uses_args'] = True
        # classes created inside another dialogue class inherit its ids and reach
        created = collections.defaultdict(set)  # class name -> files creating it
        for rel, code in src.code.items():
            for m in self.name_re.finditer(code):
                line = code[code.rfind('\n', 0, m.start()) + 1:m.start()]
                if re.search(r'\b(class|object|fun|interface)\s*$', line) or 'import' in line:
                    continue
                created[m.group(1)].add((rel, m.start()))
        by_file = collections.defaultdict(list)
        for d in self.classes.values():
            if d['span']:
                by_file[d['file']].append(d)
        for _ in range(4):
            for c in self.classes.values():
                for rel, pos in sorted(created.get(c['name'], ())):
                    if c not in self.resolve(c['name'], rel):
                        continue
                    if rel == c['file'] and c['span'] and c['span'][0] <= pos < c['span'][1]:
                        continue  # itself (newInstance)
                    host = [d for d in by_file.get(rel, ()) if d['span'][0] <= pos < d['span'][1] and d is not c]
                    host = min(host, key=lambda d: d['span'][1] - d['span'][0]) if host else None
                    if host is not None:
                        host['creates'].add(c['cls'])
                        c['ids'].update(host['ids'])
                        if host['openers']:
                            c['openers'].add(f'from {host["name"]}')
                    else:
                        c['openers'].add(f'created in {rel}')

    def resolve(self, name, rel):
        """The dialogue classes a simple name means in file `rel`: the one declared there, else the one it imports,
        else the one in its package, else every class of that name."""
        found = self.by_name.get(name, [])
        if len(found) <= 1:
            return found
        for test in (lambda c: c['file'] == rel,
                     lambda c: re.search(r'import\s+' + re.escape(c['cls']) + r'\b', self.src.raw[rel]),
                     lambda c: self.src.package[c['file']] == self.src.package[rel]):
            hits = [c for c in found if test(c)]
            if hits:
                return hits
        return found

    def add_talk_listener(self, rel, ids, lam):
        opened = sorted({m.group(1) for m in self.name_re.finditer(lam)})
        keys = []
        for m in re.finditer(r'openDialogue\s*\(\s*\w+\s*,\s*([^,()]+)', lam):
            keys += resolve_ids(self.src, rel, m.group(1))
        self.talk_listeners.append((rel, ids, opened, keys))
        for name in opened:
            for c in self.resolve(name, rel):
                c['talk_ids'].update(ids)
                c['ids'].update(ids)
                c['openers'].add(f'talk-to listener {rel}')
        for k in keys:
            for c in self.classes.values():
                if c['form'] == 'DialoguePlugin' and k in c['ids']:
                    c['openers'].add(f'talk-to listener {rel} (key {k})')

    # --- outside calls, gaps, quests
    def find_calls(self):
        for c in self.classes.values():
            text = c['text']
            local = set(re.findall(r'\b(?:val|var)\s+(\w+)', text)) | \
                set(re.findall(r'\b[A-Z][\w<>\[\]]*\s+([a-z]\w*)\s*[=;]', text))
            local -= {'player', 'npc'}
            members = {}
            self.classifier.helpers = set(re.findall(r'\b(?:fun|void|boolean|int|String|Object|Item|NPC|Location)\s+'
                                                     r'(?:<[^>]*>\s*)?([a-z]\w*)\s*\(', self.src.code[c['file']]))
            for call in scaffold.outside_calls(text, local):
                key, group, service = self.classifier.classify(call)
                if group is None:
                    continue
                prev = members.get(key)
                if prev is None or (prev[1] and not service):
                    members[key] = (group, service)
            c['members'] = [dict(call=k, group=g, service=s or 'none') for k, (g, s) in sorted(members.items())]
            c['gaps'] = sorted({m['group'] for m in c['members'] if m['service'] == 'none'})
            raw = self.src.raw[c['file']]
            a, b = c['span'] or (0, 0)
            quests = set(re.findall(r'\bQuests\.([A-Z0-9_]+)', text))
            quests |= {self.quest_by_title[t] for t in re.findall(r'"([^"]+)"', raw[a:b]) if t in self.quest_by_title
                       and re.search(r'(?i)quest', raw[a:b])}
            quests |= {self.quest_classes[o] for o in re.findall(r'\b([A-Z]\w+)\s*[.(]', text)
                       if self.quest_classes.get(o)}
            c['quests'] = sorted(quests)
            if quests and 'quests' not in c['gaps']:
                # a quest named only through a constant handed to a helper or the builder DSL
                c['members'].append(dict(call='Quests.' + c['quests'][0] + ' (constant passed on)', group='quests',
                                         service='none'))
                c['gaps'] = sorted(set(c['gaps']) | {'quests'})

    def decide(self):
        # a class needs what the dialogue classes it creates need: porting it ports them
        for c in self.classes.values():
            c['own_gaps'], c['own_quests'] = list(c['gaps']), list(c['quests'])
        for c in self.classes.values():
            seen, todo = set(), sorted(c['creates'])
            while todo:
                d = self.classes[todo.pop()]
                if d['cls'] in seen or d is c:
                    continue
                seen.add(d['cls'])
                todo += d['creates']
            c['creates_all'] = sorted(seen)
            c['gaps'] = sorted(set(c['own_gaps']).union(*(self.classes[d]['own_gaps'] for d in seen)))
            c['quests'] = sorted(set(c['own_quests']).union(*(self.classes[d]['own_quests'] for d in seen)))
        for c in self.classes.values():
            if 'quests' in c['gaps']:
                c['status'] = 'quest'
            elif c['gaps']:
                c['status'] = 'other:' + '+'.join(c['gaps'])
            else:
                c['status'] = 'plain'
            c['ported'] = self.ported.get(c['cls'], '')
            listener = any(o.startswith('talk-to listener') for o in c['openers'])
            from_class = any(o.startswith('from ') for o in c['openers'])
            if c['form'] == 'DialoguePlugin' and c['initializable'] and c['ids']:
                c['kit'] = 'open-with-args' if c['uses_args'] else 'kit'
            elif c['form'] == 'DialoguePlugin' and c['initializable']:
                c['kit'] = 'open-with-args' if c['uses_args'] else 'kit (key)'
            elif from_class and not listener:
                c['kit'] = 'kit (from a plugin)'
            elif listener:
                c['kit'] = 'listener-layer'
            else:
                c['kit'] = 'other-opener'


def split_args(text):
    parts, depth, cur = [], 0, ''
    for ch in text:
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        if ch == ',' and depth == 0:
            parts.append(cur)
            cur = ''
        else:
            cur += ch
    if cur.strip():
        parts.append(cur)
    return parts


# ---------------------------------------------------------------------------------------------------------------
# The cache snapshot (names, options, morph children): `--refresh-cache` decodes them with the opcode table of the
# pinned core/cache/def/impl/NPCDefinition.java (126 falls through to 127; unknown opcodes read nothing).

def decode_npc(data, reader):
    r = reader(data)
    name, options, children = None, [None] * 5, []
    fixed = {12: 1, 13: 2, 14: 2, 15: 2, 16: 2, 17: 8, 95: 2, 97: 2, 98: 2, 100: 1, 101: 1, 102: 2, 103: 2, 113: 4,
             114: 2, 115: 2, 119: 1, 122: 2, 123: 2, 125: 1, 126: 4, 127: 2, 128: 1, 134: 9, 135: 3, 136: 3, 137: 2}
    while r.pos < len(r.data):
        op = r.u1()
        if op == 0:
            break
        if op == 1:
            r.take(r.u1() * 2)
        elif op == 2:
            name = r.text()
        elif 30 <= op <= 34:
            options[op - 30] = r.text()
        elif op in (40, 41):
            r.take(r.u1() * 4)
        elif op == 42:
            r.take(r.u1())
        elif op == 60:
            r.take(r.u1() * 2)
        elif op in (106, 118):
            r.take(4)
            if op == 118:
                r.take(2)
            children = [r.u2() for _ in range(r.u1() + 1)]
        elif op == 121:
            r.take(r.u1() * 4)
        elif op == 249:
            for _ in range(r.u1()):
                string = r.u1() == 1
                r.take(3)
                r.text() if string else r.take(4)
        elif op in fixed:
            r.take(fixed[op])
    return name, options, sorted({c for c in children if c != 65535})


def refresh_cache(ids):
    import prepare_visual
    cache = prepare_visual.Cache(ROOT / 'assets/cache')
    out, todo, done = {}, set(ids), set()
    while todo:
        npc = todo.pop()
        done.add(npc)
        try:
            data = cache.file(18, npc >> 7, npc & 0x7f)
        except (KeyError, IndexError):
            out[str(npc)] = None  # not in the cache: recorded, so the census can say so
            continue
        name, options, children = decode_npc(data, prepare_visual.Reader)
        out[str(npc)] = dict(name=name, options=options, children=children)
        todo |= set(children) - done
    snapshot = dict(source='assets/cache (the pinned server cache), index 18, decoded by tools/dialogue_census.py',
                    upstream=json.loads(read(ROOT / 'upstream.lock.json'))['server']['commit'],
                    npcs=dict(sorted(out.items(), key=lambda kv: int(kv[0]))))
    text = '{\n' + ',\n'.join(
        f'{json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}' if k != 'npcs' else
        '"npcs": {\n' + ',\n'.join(f'{json.dumps(i)}: {json.dumps(d, ensure_ascii=False)}'
                                   for i, d in v.items()) + '\n}'
        for k, v in snapshot.items()) + '\n}\n'
    SNAPSHOT.write_text(text, encoding='utf-8', newline='\n')
    print(f'{SNAPSHOT.relative_to(ROOT)}: {len(out)} NPC definitions')


# ---------------------------------------------------------------------------------------------------------------
# The plan

# Groundwork batches: the missing groups each batch would make shared services (the order is computed).
BATCHES = [
    ('Everyday verbs', 'ContentAPI and player members every kind of content calls (the common-verbs work): '
     'containers, attributes, messages, chat, animations, graphics, varps, interfaces, skills, random draws, locks, '
     'location reads, the ContentAPI dialogue helpers, the clock, definitions, settings',
     {'containers', 'attributes', 'messages', 'chat', 'animations', 'graphics', 'varps', 'interfaces', 'skills',
      'random', 'locks', 'location', 'dialogue-api', 'clock', 'hint-icons', 'audio', 'definitions',
      'server-settings', 'player-identity', 'saved-data'}),
    ('Quests', 'quest stage reads and writes, start/finish, requirements (world/quests, #96, plus each quest class)',
     {'quests'}),
    ('NPCs and the world', 'the talking NPC\'s own state (animate, face, attack, transform, clear), finding NPCs and '
     'scenery, movement, pulses and queued scripts, ground items, combat',
     {'npc-control', 'world-queries', 'movement', 'pulses-and-scripts', 'combat', 'ground-items'}),
    ('Travel', 'teleports, ships, carpets, gliders and other travel a dialogue starts', {'teleports-and-travel'}),
    ('Shops, banks and capes', 'shops opened other than through npc.openShop, bank/GE accounts, skillcapes, '
     'ironman modes', {'shops', 'bank-and-ge', 'skillcapes', 'ironman'}),
    ('Diaries and emotes', 'achievement diary tasks and rewards, emote unlocks', {'diaries', 'emotes'}),
    ('Skills and systems', 'farming, slayer, familiars, construction, jobs, spellbooks',
     {'farming', 'slayer', 'familiars', 'construction', 'jobs', 'spellbooks'}),
    ('Activities and events', 'cutscenes, activities and minigames, random events, Tutorial Island, social, '
     'dialogues that register plugins', {'cutscenes-and-activities', 'random-events', 'tutorial-island', 'social',
                                         'plugin-registration'}),
]
CASE_BY_CASE = 'Case by case'
READY_KIT = ('kit', 'kit (key)', 'kit (from a plugin)')
REACHES = ('kit', 'kit (key)', 'kit (from a plugin)', 'open-with-args', 'listener-layer', 'other-opener')


def batch_of(group):
    for name, _, groups in BATCHES:
        if group in groups:
            return name
    return CASE_BY_CASE


def build(census, snapshot, ported):
    classes = census.classes
    spawns, names = load_spawns(), load_names()
    defs = {int(k): v for k, v in snapshot['npcs'].items()}

    # region -> area by vote of the region-folder classes whose NPCs spawn there
    votes = collections.defaultdict(collections.Counter)
    for c in classes.values():
        if not c['file'].startswith('content/region/'):
            continue
        for i in c['talk_ids'] or c['ids']:
            for x, y, _ in spawns.get(i, ()):
                votes[region_of(x, y)][c['area']] += 1
    region_area = {r: sorted(v.items(), key=lambda kv: (-kv[1], kv[0]))[0][0] for r, v in votes.items()}

    def area_of_ids(ids):
        count = collections.Counter()
        for i in ids:
            for x, y, _ in spawns.get(i, ()):
                a = region_area.get(region_of(x, y))
                if a:
                    count[a] += 1
        return sorted(count.items(), key=lambda kv: (-kv[1], kv[0]))[0][0] if count else ''

    def class_row(c):
        regions = sorted({region_of(x, y) for i in c['ids'] for x, y, _ in spawns.get(i, ())})
        return dict(cls=c['cls'], file=c['file'], form=c['form'], extends=c['extends'],
                    initializable=c['initializable'], ids=sorted(c['ids']), talk_ids=sorted(c['talk_ids']),
                    openers=sorted(c['openers']), uses_args=c['uses_args'], area=c['area'],
                    spawn_area=area_of_ids(c['ids']), regions=regions, module_area=scaffold.area_of(c['file']),
                    members=c['members'], own_gaps=c['own_gaps'], creates=c['creates_all'], gaps=c['gaps'],
                    quests=c['quests'], status=c['status'],
                    ported=ported.get(c['cls'], ''), kit=c['kit'],
                    in_flight='' if c['cls'] in ported else IN_FLIGHT.get(c['cls'], ''))
    rows = sorted((class_row(c) for c in classes.values()), key=lambda r: (r['file'], r['cls']))
    # a class created by a ported class is ported with it (Donie's DialogueLabeller files)
    for r in rows:
        if r['ported']:
            for created in r['creates']:
                row = next(x for x in rows if x['cls'] == created)
                row['ported'] = row['ported'] or 'with ' + r['cls'].rsplit('.', 1)[1]
    by_cls = {r['cls']: r for r in rows}

    ids = set(spawns) | {i for r in rows for i in r['ids']}
    talkers, others = collections.defaultdict(list), collections.defaultdict(list)
    for r in rows:
        for i in r['talk_ids']:
            talkers[i].append(r['cls'])
        for i in set(r['ids']) - set(r['talk_ids']):
            others[i].append(r['cls'])
    npcs = []
    for i in sorted(ids):
        d = defs.get(i) or {}
        options = [o for o in d.get('options', []) if o and o.lower() != 'hidden']
        locs = spawns.get(i, [])
        handlers = sorted(talkers.get(i, []))
        status = npc_status(handlers or sorted(others.get(i, [])), by_cls, options, d.get('children', []), talkers)
        npcs.append(dict(id=i, name=names.get(i) or d.get('name') or '', in_cache=defs.get(i) is not None,
                         options=options,
                         children=d.get('children', []), spawns=len(locs), first=list(locs[0]) if locs else None,
                         regions=sorted({region_of(x, y) for x, y, _ in locs}), area=area_of_ids([i]),
                         talk=handlers, other_classes=sorted(others.get(i, [])),
                         option_handlers=sorted({f'{o}: {f}' for o, f in census.option_handlers.get(i, ())}),
                         status=status))
    open_rows = [r for r in rows if not r['ported']]
    return dict(rows=rows, npcs=npcs, gaps=gap_table(open_rows), batches=batch_plan(open_rows),
                waves=wave_plan(rows, ported), region_area=region_area, talk_listeners=len(census.talk_listeners))


def npc_status(handlers, by_cls, options, children, talkers):
    if handlers:
        statuses = [by_cls[h]['status'] for h in handlers]
        if all(by_cls[h]['ported'] for h in handlers):
            return 'ported'
        if 'quest' in statuses:
            return 'quest'
        other = [s for s in statuses if s.startswith('other')]
        return other[0] if other else 'plain'
    if any(talkers.get(c) for c in children):
        return 'morph (child handled)'
    if any(o.lower() == 'talk-to' for o in options):
        return 'no handler'
    return 'no dialogue'


def gap_table(open_rows):
    alone, with_quests, partly = collections.Counter(), collections.Counter(), collections.Counter()
    for r in open_rows:
        g = set(r['gaps'])
        for x in g:
            if g == {x}:
                alone[x] += 1
            else:
                partly[x] += 1
                if g == {x, 'quests'}:
                    with_quests[x] += 1
    groups = sorted(set(alone) | set(partly), key=lambda x: (-alone[x], -(alone[x] + partly[x]), x))
    return [dict(group=g, batch=batch_of(g), alone=alone[g], with_quests=with_quests[g], partly=partly[g],
                 total=alone[g] + partly[g], note=GROUP_NOTES.get(g, '')) for g in groups]


def batch_plan(open_rows):
    """The batches in the order that unlocks the most classes first (greedy), with what each unlocks."""
    blocked = [set(batch_of(g) for g in r['gaps']) for r in open_rows if r['gaps']]
    names = [b[0] for b in BATCHES] + [CASE_BY_CASE]
    done, order = set(), []
    while len(order) < len(names):
        best = max((n for n in names if n not in done),
                   key=lambda n: (sum(1 for b in blocked if b <= done | {n} and not b <= done),
                                  sum(1 for b in blocked if n in b), -names.index(n)))
        unlocked = sum(1 for b in blocked if b <= done | {best} and not b <= done)
        done.add(best)
        groups = next((sorted(g) for n, _, g in BATCHES if n == best), [])
        desc = next((d for n, d, _ in BATCHES if n == best),
                    'content-specific members (content:<Class>) and unclassified ones: each class decides')
        order.append(dict(batch=best, groups=groups, description=desc,
                          alone=sum(1 for b in blocked if b == {best}), unlocked_in_order=unlocked,
                          cumulative=sum(1 for b in blocked if b <= done),
                          touches=sum(1 for b in blocked if best in b)))
    return order


def wave_plan(rows, ported):
    existing = {w.split('content::')[1].split('::')[0] for w in ported.values() if 'content::' in w}
    files = collections.defaultdict(list)
    for r in rows:
        files[r['file']].append(r)
    ready = []
    for rel, rs in sorted(files.items()):
        open_rs = [r for r in rs if not r['ported']]
        if not open_rs or any(r['cls'] in IN_FLIGHT for r in open_rs):
            continue
        if not all(r['status'] == 'plain' and r['kit'] in READY_KIT for r in open_rs):
            continue
        if not any(r['talk_ids'] or r['kit'] == 'kit (key)' for r in open_rs):
            continue
        ready.append(dict(file=rel, classes=[r['cls'].rsplit('.', 1)[1] for r in open_rs],
                          ids=sorted({i for r in open_rs for i in r['talk_ids']}),
                          module_area=open_rs[0]['module_area'], area=open_rs[0]['area'],
                          spawn_area=next((r['spawn_area'] for r in open_rs if r['spawn_area']), ''),
                          services=sorted({m['service'] for r in open_rs for m in r['members']
                                           if m['service'] != 'none'})))
    by_area = collections.defaultdict(list)
    for f in ready:
        by_area[f['module_area']].append(f)
    kingdom = {f['module_area']: f['area'].split('/')[0] for f in ready}
    chunks, small = [], collections.defaultdict(list)
    for area, fs in sorted(by_area.items()):
        if len(fs) >= 3:
            n = -(-len(fs) // 6)
            size = -(-len(fs) // n)
            chunks += [fs[i:i + size] for i in range(0, len(fs), size)]
        else:
            small[kingdom[area]].append(fs)
    for _, groups in sorted(small.items()):
        cur = []
        for fs in groups:
            if cur and len(cur) + len(fs) > 6:
                chunks.append(cur)
                cur = []
            cur += fs
        if cur:
            chunks.append(cur)
    waves = []
    for n, fs in enumerate(sorted(chunks, key=lambda fs: (fs[0]['area'], fs[0]['file'])), 1):
        areas = sorted({f['module_area'] for f in fs})
        waves.append(dict(wave=n, areas=sorted({f['area'] for f in fs}), module_areas=areas,
                          spread=[dict(file=f'crates/server/src/world/content/{a}/mod.rs', new_area=a not in existing)
                                  for a in areas], files=fs))
    return waves


# ---------------------------------------------------------------------------------------------------------------
# Output

def cell(text):
    return str(text).replace('|', '\\|')


def short(rel):
    return rel.replace('content/region/', 'region/').replace('content/', '')


def fmt_ids(ids, limit=8):
    ids = sorted(set(ids))
    if not ids:
        return '-'
    runs, start, prev = [], ids[0], ids[0]
    for i in ids[1:] + [None]:
        if i is not None and i == prev + 1:
            prev = i
            continue
        runs.append(f'{start}' if start == prev else f'{start}-{prev}')
        if i is not None:
            start = prev = i
    return ', '.join(runs[:limit]) + (f', ... ({len(ids)} ids)' if len(runs) > limit else '')


REACH_MEANING = {
    'kit': 'a DialoguePlugin the class scan registers with getIds, opened with the NPC alone: the kit\'s '
           '`register` + `openId`',
    'kit (key)': 'a scanned DialoguePlugin without NPC ids, opened by its key from other content (the kit opens it; '
                 'the opener is the other content\'s port)',
    'kit (from a plugin)': 'a DialogueFile/Labeller/Builder file (or a nested class) created by a dialogue class the '
                           'kit reaches: ported with that class',
    'open-with-args': 'a scanned DialoguePlugin that reads arguments beyond the NPC, or that other code opens with '
                      'arguments: needs open-with-args (kit v2)',
    'listener-layer': 'opened from a Talk-to InteractionListener or option handler: needs the listener layer',
    'other-opener': 'created only by other code (an item, scenery, a quest class, a zone, a command) or not '
                    'registered at all: ported with whatever opens it',
}


def render_md(data):
    rows, npcs, gaps, batches, waves = data['rows'], data['npcs'], data['gaps'], data['batches'], data['waves']
    open_rows = [r for r in rows if not r['ported']]
    forms = collections.Counter(r['form'] for r in rows)
    status = collections.Counter(r['status'].split(':')[0] for r in open_rows)
    ready_classes = sum(len(f['classes']) for w in waves for f in w['files'])
    ready_files = sum(len(w['files']) for w in waves)
    talk_npcs = [n for n in npcs if n['talk'] or any(o.lower() == 'talk-to' for o in n['options'])]
    spawned = sum(1 for n in npcs if n['spawns'])
    out = []
    w = out.append
    w('# Dialogue census (whole world)')
    w('')
    w('Generated by `python tools/dialogue_census.py` from the pinned source; `--check` verifies it in CI. Do not edit '
      'it by hand: change the tool and regenerate. [dialogue-census.json](dialogue-census.json) has the same data '
      'for tools, with every outside member of every class and the service answering it. It extends the hand-made '
      '[Lumbridge census](lumbridge-census.md) (PR #97) to every dialogue class under `content/` and every NPC id '
      'spawned anywhere or registered by a dialogue class, and turns it into the porting plan: what blocks what, '
      'which groundwork unlocks the most, and the waves that can be ported now.')
    w('')
    w('## Rules for changes')
    w('')
    w('- Regenerate with `python tools/dialogue_census.py` after changing the tool, `tools/content_scaffold.py` '
      '(its `SHARED_SERVICES` or call extractor), the fixtures it reads or the cache snapshot, and commit '
      '`docs/dialogue-census.md` and `docs/dialogue-census.json` together. CI runs `--check` (oracle/ci.toml, with '
      'the NPC definition oracle); `python tools/run_oracles.py --check-inputs` checks its inputs are declared.')
    w('- The ported set is recorded in the JSON and `--check` uses it: a port\'s PR does not regenerate the census '
      '(parallel ports would conflict on it). Regenerate when planning the next waves; that reads every '
      '`pub const PORT`.')
    w('- A new shared service: add its pattern to `content_scaffold.SHARED_SERVICES` (the kit and the census both '
      'read it) or, for a dialogue-host member, to `LIVE_EXTRA` in the tool, then regenerate. Group and library '
      'rules are `GROUPS` and `LIBRARY`; say in the PR which classes moved.')
    w('- `tools/dialogue_census_npcs.json` is decoded from the pinned cache (`--refresh-cache`, needs assets/cache). '
      'Never edit it by hand.')
    w('- Docs and tools only: nothing here changes the server.')
    w('')
    w('## Headline')
    w('')
    w(f'- **{len(rows)} dialogue classes** in {len({r["file"] for r in rows})} files under `content/`: '
      + ', '.join(f'{forms[f]} {f}' for f in FORMS) + f'. {len(rows) - len(open_rows)} are ported.')
    w(f'- Of the {len(open_rows)} not ported: **{status["plain"]} plain** (every outside call found is a shared '
      f'service answered today), **{status["quest"]} quest** (read or change quest state), **{status["other"]} '
      'other** (need another missing service or system).')
    w(f'- **Ready now: {ready_classes} classes in {ready_files} files**: plain, and reachable by the kit as it is, '
      f'in {len(waves)} waves.')
    w(f'- **{len(npcs)} NPC ids**: {spawned} spawned at start-up and {len(npcs) - spawned} only registered by a '
      f'dialogue class; {len(talk_npcs)} have a Talk-to option or a dialogue handler.')
    w('- Biggest gaps (classes they alone block / all they block): '
      + ', '.join(f'{g["group"]} {g["alone"]}/{g["total"]}' for g in gaps[:6]) + '.')
    w('')
    w('| Status (not ported) | Classes | Reachable by the kit today | Need open-with-args | Need the listener layer '
      '| Opened by other code |')
    w('| --- | --- | --- | --- | --- | --- |')
    for s in ('plain', 'quest', 'other'):
        rs = [r for r in open_rows if r['status'].split(':')[0] == s]
        w(f'| {s} | {len(rs)} | {sum(r["kit"] in READY_KIT for r in rs)} | '
          f'{sum(r["kit"] == "open-with-args" for r in rs)} | {sum(r["kit"] == "listener-layer" for r in rs)} | '
          f'{sum(r["kit"] == "other-opener" for r in rs)} |')
    w('')

    w('## The service gaps, ranked')
    w('')
    w('Each missing shared service or system: a group of outside members nothing answers today, over the '
      f'{len(open_rows)} classes not ported. **Alone**: classes whose only gap it is (it makes them plain). **With '
      'quests**: classes whose gaps are it and quests. **Partly**: every class that needs it among other gaps (the '
      'with-quests ones included). Ranked by alone, then in all.')
    w('')
    w('| # | Gap | Batch | Alone | With quests | Partly | In all | What it is |')
    w('| --- | --- | --- | --- | --- | --- | --- | --- |')
    singles = []
    for n, g in enumerate(gaps, 1):
        if g['group'].startswith('content:') and g['total'] < 2:
            singles.append(g['group'].split(':', 1)[1])
            continue
        w(f'| {n} | {g["group"]} | {g["batch"]} | {g["alone"]} | {g["with_quests"]} | {g["partly"]} | '
          f'{g["total"]} | {cell(g["note"])} |')
    if singles:
        w('')
        w(f'Also {len(singles)} content classes that one dialogue each calls into (`content:<Class>`, case by case): '
          + ', '.join(singles) + '.')
    w('')
    w('### Suggested groundwork batches')
    w('')
    w('The gaps grouped into batches, in the order that makes the most classes plain soonest: each is the batch that '
      'completes the most classes given the ones above it. **Alone**: classes only that batch blocks. **Unlocked in '
      'order**: classes that become plain when it lands after the ones above. **Cumulative**: classes made plain by '
      f'the batches so far (on top of the {status["plain"]} plain today). **Touches**: every class it helps. A plain '
      'class still needs its reach (Kit coverage) to be portable.')
    w('')
    w('| Order | Batch | Groups | Alone | Unlocked in order | Cumulative | Touches |')
    w('| --- | --- | --- | --- | --- | --- | --- |')
    for n, b in enumerate(batches, 1):
        groups = ', '.join(b['groups']) if b['groups'] else '`content:*`, unclassified'
        w(f'| {n} | **{b["batch"]}**: {cell(b["description"])} | {groups} | {b["alone"]} | '
          f'{b["unlocked_in_order"]} | {b["cumulative"]} | {b["touches"]} |')
    w('')

    w('## Kit coverage')
    w('')
    w('How the original reaches each class, and so whether the content kit (docs/content-porting.md) can port it '
      'today:')
    w('')
    w('| Reach | Meaning | Not ported | Of them plain |')
    w('| --- | --- | --- | --- |')
    for k in REACHES:
        rs = [r for r in open_rows if r['kit'] == k]
        w(f'| {k} | {REACH_MEANING[k]} | {len(rs)} | {sum(r["status"] == "plain" for r in rs)} |')
    w('')
    w('| Form (not ported) | Classes | ' + ' | '.join(REACHES) + ' |')
    w('| --- | --- | ' + ' | '.join('---' for _ in REACHES) + ' |')
    for f in FORMS:
        rs = [r for r in open_rows if r['form'] == f]
        w(f'| {f} | {len(rs)} | ' + ' | '.join(str(sum(r['kit'] == k for r in rs)) for k in REACHES) + ' |')
    w('')
    w(f'The kit ports DialoguePlugins today (and the DialogueFile, DialogueLabeller and DialogueBuilderFile classes '
      f'they create); {data["talk_listeners"]} Talk-to registrations (`on(ids, IntType.NPC, ..."talk-to"...)` and '
      'talk-to option handlers) wait for the listener layer, which would also reach the files they open.')
    w('')
    w('Plain classes that wait only on the kit:')
    w('')
    w('| Reach | Classes |')
    w('| --- | --- |')
    for k in ('open-with-args', 'listener-layer', 'other-opener'):
        rs = [r for r in open_rows if r['status'] == 'plain' and r['kit'] == k]
        names = ', '.join(r['cls'].rsplit('.', 1)[1] for r in rs[:80])
        w(f'| {k} ({len(rs)}) | {names}{" ..." if len(rs) > 80 else ""} |')
    w('')

    w('## Ready-now waves')
    w('')
    w(f'Every file whose unported dialogue classes are all plain and reachable by the kit today ({ready_files} files, '
      f'{ready_classes} classes), grouped by the native module area its port adds a `pub mod` line to '
      '(`world/content/<area>/mod.rs`, the scaffold\'s `area_of`) into waves of three to six files; areas with '
      'fewer files are merged within their kingdom. **Spread**: the shared files a wave edits beyond its own new '
      'files and its rows in docs/content-index.md. Waves in different areas share no `mod.rs`; two waves of one area '
      'add sorted lines to the same `mod.rs` (take both sides). **Services**: the shared services its classes call.')
    w('')
    flying = [r for r in rows if r['in_flight']]
    if flying:
        w(f'Left out as in flight (open PRs, `IN_FLIGHT` in the tool): '
          + ', '.join(f'{r["cls"].rsplit(".", 1)[1]} ({r["in_flight"]})' for r in flying) + '.')
        w('')
    new_areas = sorted({s['file'].split('/')[-2] for wave in waves for s in wave['spread'] if s['new_area']})
    old_areas = sorted({s['file'].split('/')[-2] for wave in waves for s in wave['spread'] if not s['new_area']})
    w(f'**New areas.** {len(new_areas)} of the {len(new_areas) + len(old_areas)} areas have no '
      '`world/content/<area>/` module yet (marked *new* below); the first port in each would also add '
      '`pub mod <area>;` to `world/content/mod.rs`, so parallel waves would all edit that one file. Land one small '
      'prep PR first that adds every new area\'s empty `mod.rs` and its line, and no wave then touches '
      '`world/content/mod.rs`: ' + ', '.join(f'`{a}`' for a in new_areas) + '. Note that the scaffold\'s '
      '`area_of` maps a kingdom-level folder (`region/<kingdom>/dialogue/`, `region/<kingdom>/quest/`) to the '
      'area `dialogue` or `quest`, so those files from every kingdom share one module.')
    w('')
    for wave in waves:
        w(f'### Wave {wave["wave"]}: {", ".join(wave["areas"])}')
        w('')
        w('Spread: ' + '; '.join(f'`{s["file"].replace("crates/server/src/", "")}`'
                                 + (' (*new*)' if s['new_area'] else '')
                                 for s in wave['spread']) + '.')
        w('')
        w('| File (`content/...`) | Classes | Ids | Spawns in | Services |')
        w('| --- | --- | --- | --- | --- |')
        for f in wave['files']:
            w(f'| `{short(f["file"])}` | {", ".join(f["classes"])} | {fmt_ids(f["ids"])} | '
              f'{f["spawn_area"] or "-"} | {cell(", ".join(f["services"])) or "none"} |')
        w('')

    w('## Every dialogue class')
    w('')
    w('By source area. **Reach**: how the original opens it (Kit coverage). **Gaps**: the missing groups of its '
      'outside members (each member, with the service answering it, is in the JSON). **Ids**: the NPC ids it '
      'registers or is opened for.')
    w('')
    by_area = collections.defaultdict(list)
    for r in rows:
        by_area[r['area']].append(r)
    for area, rs in sorted(by_area.items()):
        w(f'### {area}')
        w('')
        w('| Class | Form | Ids | Reach | Status | Gaps | Quests | Ported |')
        w('| --- | --- | --- | --- | --- | --- | --- | --- |')
        for r in rs:
            state = cell(r['ported']) or (f'in flight ({r["in_flight"]})' if r['in_flight'] else 'no')
            w(f'| `{short(r["file"])}` {r["cls"].rsplit(".", 1)[1]} | {r["form"].replace("Dialogue", "") or "Plugin"} '
              f'| {fmt_ids(r["ids"], 4)} | {r["kit"]} | {r["status"].split(":")[0]} | {", ".join(r["gaps"]) or "-"} '
              f'| {", ".join(q.lower() for q in r["quests"]) or "-"} | {state} |')
        w('')

    w('## Every NPC with a Talk-to or a dialogue')
    w('')
    w(f'{len(talk_npcs)} of the {len(npcs)} ids (the rest, without either, are in the JSON with their other option '
      'handlers). **Status**: from its Talk-to classes (quest, then other, then plain; `ported` when all are); '
      '`no handler`: the cache has Talk-to but no class registers the id, so Talk-to opens nothing in the original; '
      '`morph (child handled)`: a morphing NPC whose child has a handler; `no dialogue`: registered by a class '
      'without a Talk-to.')
    w('')
    w('| Id | Name | Options | Spawns | Area (regions) | Talk-to classes | Status |')
    w('| --- | --- | --- | --- | --- | --- | --- |')
    for n in talk_npcs:
        regions = ', '.join(str(r) for r in n['regions'][:3]) + (' ...' if len(n['regions']) > 3 else '')
        talk = ', '.join(t.rsplit('.', 1)[1] for t in n['talk']) or '-'
        where = (n['area'] or '-') + (f' ({regions})' if regions else '')
        w(f'| {n["id"]} | {cell(n["name"]) or "-"} | {cell(", ".join(n["options"])) or "-"} | {n["spawns"]} | '
          f'{where} | {talk} | {n["status"].split(":")[0]} |')
    w('')

    w('## Method')
    w('')
    w('- **Classes.** Every class under `content/` that extends DialoguePlugin, DialogueFile, DialogueLabeller or '
      'DialogueBuilderFile, directly or through another class (superclasses resolved across the whole tree). A '
      'class nested in another is its own row and the outer one\'s members exclude it; anonymous classes '
      '(`object : DialogueFile()`) belong to the class that writes them.')
    w('- **Ids, by id across the whole tree.** A scanned (`@Initializable`) DialoguePlugin\'s `getIds()`; a Talk-to '
      'listener (`on(ids, IntType.NPC, ..."talk-to"...)` anywhere under src/main) gives its ids to the dialogue '
      'classes its handler creates and to the plugin key it opens; an NPC option handler '
      '(`NPCDefinition.forId(id).getHandlers().put("option:talk-to", ...)`); a class created inside another dialogue '
      'class inherits that class\'s ids. Ids are `NPCs.NAME_<id>` constants, literals, and identifiers resolved '
      'through their initializers (in the file, or `Owner.FIELD` in the owner\'s file), ranges expanded. A simple '
      'class name shared by several classes resolves to the one in the same file, then the imported one, then the '
      'one in the same package.')
    w('- **Spawns, regions and areas.** fixtures/npc-spawns/npc_spawns.json (the pinned start-up spawns); region = '
      '`(x >> 6) << 8 | (y >> 6)`. A region\'s area is the source area (`kingdom/area` under content/region) of '
      'most of the dialogue classes whose NPCs spawn in it; an NPC\'s area is that of most of its spawns.')
    w('- **Options and morphs.** Decoded from the pinned cache (index 18) with the server\'s NPCDefinition opcode '
      'table into tools/dialogue_census_npcs.json; names from fixtures/npc-definitions/npc_configs.json, else the '
      'cache\'s.')
    w('- **Outside members.** tools/content_scaffold.py\'s `outside_calls` (the kit\'s own heuristic) over the '
      'class\'s text, arguments dropped and Kotlin property reads written as getters. Each is the dialogue library '
      '(`LIBRARY`: the DSLs, the interpreter, values, locals, the file\'s own helper functions), a call a shared '
      'service answers today (the scaffold\'s `SHARED_SERVICES` and the tool\'s `LIVE_EXTRA`; the JSON names the '
      'service), or a gap of a group (`GROUPS`). A call into a content class no rule names is `content:<Class>` '
      '(`quests` when that class sits in a quest folder); anything else is `unclassified`. A class that names a '
      '`Quests` constant without a quest call (a builder\'s `onQuestStages`, a helper) counts as touching quests.')
    w('- **Status.** `plain`: no gap. `quest`: a quests gap (whatever else). `other:<groups>`: the other gaps. A '
      'ported class keeps the status of what it needed.')
    w('- **Reach.** How the original opens the class (Kit coverage). Arguments: the class reads `args[1..]` or '
      'compares `args.size`, or some `DialogueInterpreter.open(key, ...)` passes more than the NPC for one of its ids.')
    w('- **What the rules miss** (as the scaffold says of its list): calls through a local variable, an implicit '
      '`it`, an extension receiver or another call\'s result; the bodies of the file\'s own helper functions, of the '
      'listener that opens a class and of a superclass (FarmerDialogue, ...). `plain` means no gap was found: read '
      'the source before porting, as the kit asks. The Lumbridge rows agree with the hand-made census except where '
      'it read past the text: ManDialoguePlugin\'s cider branch runs only with an Item argument that no caller '
      'passes, so the hand-made census calls it plain; here it is `other:attributes` with reach open-with-args.')
    w('')
    return '\n'.join(out) + '\n'


def render_json(data, ported, inputs):
    open_rows = [r for r in data['rows'] if not r['ported']]
    return json.dumps(dict(
        generator='tools/dialogue_census.py (docs/dialogue-census.md describes the fields)', inputs=inputs,
        ported=ported,
        summary=dict(classes=len(data['rows']), not_ported=len(open_rows),
                     status=dict(sorted(collections.Counter(r['status'].split(':')[0] for r in open_rows).items())),
                     reach=dict(sorted(collections.Counter(r['kit'] for r in open_rows).items())),
                     npcs=len(data['npcs']), spawned=sum(1 for n in data['npcs'] if n['spawns']),
                     waves=len(data['waves']),
                     ready_files=sum(len(w['files']) for w in data['waves']),
                     ready_classes=sum(len(f['classes']) for w in data['waves'] for f in w['files'])),
        gaps=data['gaps'], batches=data['batches'],
        waves=[dict(wave=w['wave'], areas=w['areas'], module_areas=w['module_areas'], spread=w['spread'],
                    files=[dict(file=f['file'], classes=f['classes'], ids=f['ids'], services=f['services'])
                           for f in w['files']]) for w in data['waves']],
        classes=data['rows'], npcs=data['npcs'],
        region_areas={str(k): v for k, v in sorted(data['region_area'].items())},
    ), indent=1, ensure_ascii=False) + '\n'


def inputs_of():
    # data only: a change to the tools shows in the output itself, not in a hash
    files = [SPAWNS, CONFIGS, SNAPSHOT]
    out = {p.relative_to(ROOT).as_posix(): sha(p) for p in files}
    out['upstream.server'] = json.loads(read(ROOT / 'upstream.lock.json'))['server']['commit']
    return out


def generate(ported):
    if not SNAPSHOT.is_file():
        sys.exit(f'{SNAPSHOT.relative_to(ROOT)} is missing: run --refresh-cache (needs assets/cache)')
    census = Census(ported)
    snapshot = json.loads(read(SNAPSHOT))
    data = build(census, snapshot, ported)
    missing = sorted({n['id'] for n in data['npcs']} - {int(k) for k in snapshot['npcs']})
    if missing:
        sys.exit(f'{len(missing)} ids are not in {SNAPSHOT.relative_to(ROOT)} (first {missing[:10]}): '
                 'run --refresh-cache')
    return render_md(data), render_json(data, ported, inputs_of())


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--check', action='store_true', help='verify the committed output; exit 1 if it differs')
    parser.add_argument('--refresh-cache', action='store_true', help='re-decode the NPC snapshot from assets/cache')
    args = parser.parse_args()
    if not SRC.is_dir():
        sys.exit(f'{SRC} is missing: run `cargo xtask bootstrap`')
    if args.refresh_cache:
        census = Census(ported_from_tree())
        ids = set(load_spawns()) | {i for c in census.classes.values() for i in c['ids']} | \
            set(census.option_handlers)
        refresh_cache(i for i in ids if 0 <= i < MAX_NPC)
        return
    if args.check:
        if not OUT_JSON.is_file():
            sys.exit(f'{OUT_JSON.relative_to(ROOT)} is missing: run tools/dialogue_census.py')
        md, js = generate(json.loads(read(OUT_JSON))['ported'])
        bad = []
        for path, text in ((OUT_MD, md), (OUT_JSON, js)):
            have = read(path).replace('\r\n', '\n') if path.is_file() else ''
            if have != text:
                bad.append(path.relative_to(ROOT).as_posix())
                print('\n'.join(list(difflib.unified_diff(have.splitlines(), text.splitlines(), str(path),
                                                          'generated', lineterm='', n=0))[:40]))
        if bad:
            sys.exit('dialogue census out of date: run `python tools/dialogue_census.py` and commit ' + ', '.join(bad))
        print('dialogue census: up to date')
        return
    md, js = generate(ported_from_tree())
    OUT_MD.write_text(md, encoding='utf-8', newline='\n')
    OUT_JSON.write_text(js, encoding='utf-8', newline='\n')
    print(f'wrote {OUT_MD.relative_to(ROOT)} and {OUT_JSON.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
