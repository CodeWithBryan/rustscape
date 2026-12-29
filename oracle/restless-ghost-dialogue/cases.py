"""Cases for restless-ghost-dialogue: what the original RestlessGhostDialogue, RestlessGhostPlugin, RestlessGhostSkull
and SkullDropPlugin do, recorded by oracle/restless-ghost-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, equipment, bankItems, freeSlots)
plus the quest kit's `questClasses` (RestlessGhost) and `questStages`. Actions: `register` (the dialogue), `openId`
(Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button), `registerOption` (a handler's
newInstance), `resetStatic` (RestlessGhostPlugin.GHOST cleared), `sceneryOption`, `useWith`, `itemOption` and `pulse`.
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhost'
PLUGIN = 'content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostPlugin'
SKULL_PLUGIN = 'content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostSkull'
DROP = 'content.region.misthalin.lumbridge.quest.therestlessghost.SkullDropPlugin'
NPC = 457
INDEX = 25
AMULET, SKULL = 552, 964

NEEDED_EVENTS = ['abstractNpc', 'npcSetInvisible', 'npcInvisible', 'submitPulse', 'sceneryReplace', 'npcCreate',
                 'combatStyle', 'combatAttack', 'addHandler', 'setVarp', 'lock']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
RESET = {'op': 'resetStatic', 'class': PLUGIN, 'field': 'GHOST'}
SETUP = [RESET, {'op': 'registerOption', 'class': PLUGIN}, {'op': 'registerOption', 'class': SKULL_PLUGIN},
         {'op': 'registerOption', 'class': DROP}]
AT = {2145: [3250, 3193, 0], 15061: [3250, 3193, 0], 15052: [3249, 3193, 0], 15053: [3248, 3193, 0],
      15050: [3120, 9567, 0], 15051: [3120, 9567, 0]}
WORN = {'equipment': {str(AMULET): 1}}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def S(id, option, at=None):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': at or AT[id]}


def U(with_, item=SKULL):
    return {'op': 'useWith', 'item': item, 'with': with_, 'at': AT.get(with_, [3250, 3193, 0])}


DROP_SKULL = {'op': 'itemOption', 'id': SKULL, 'option': 'drop'}
PULSE = {'op': 'pulse', 'i': 0}


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [SKULL, AMULET])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    # Without the amulet worn: the ghost's three answers.
    for stage in (0, 20):
        menu = start + C(2)
        yield case(f'stage {stage}, no amulet: wooo', start + C(1), 2, stage=stage)
        yield from walk(f'stage {stage}, no amulet: no ghost speak', menu, [O(1)] + C(4), stage=stage)
        yield from walk(f'stage {stage}, no amulet: interesting', menu, [O(2)] + C(8), stage=stage)
        yield from walk(f'stage {stage}, no amulet: treasure', menu, [O(3)] + C(6), stage=stage)
        yield case(f'stage {stage}, no amulet: an unknown button', menu + [H(9)], 3, stage=stage)
    yield case('amulet held, not worn', start + C(1), 2, stage=20, inventory={str(AMULET): 1})
    # Worn.
    yield from walk('stage 20: the story', start, C(15), stage=20, **WORN)
    yield from walk('stage 30: not found', start, C(5), stage=30, **WORN)
    yield case('stage 30: skull held', start + C(2), 3, stage=30, inventory={str(SKULL): 1}, **WORN)
    yield case('stage 30: skull held, Continue', start + C(3), None, stage=30, inventory={str(SKULL): 1}, **WORN)
    yield from walk('stage 40: found', start, C(4), stage=40, **WORN)
    for stage in (0, 10, 100, 35, -1):
        yield from walk(f'stage {stage}: fine', start, C(2), stage=stage, **WORN)
    yield case('unregistered, worn', start + C(1), 2, registered=False, **WORN)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], 2)

    # RestlessGhostPlugin, RestlessGhostSkull, SkullDropPlugin.
    yield case('plugins: registration', SETUP, 1)
    yield case('skull handler registration', SETUP, 2)
    yield case('drop registration', SETUP, 3)
    n = len(SETUP)
    for stage in (0, 10, 40, 100):
        yield case(f'open the coffin at {stage}', SETUP + [S(2145, 'open')], n, stage=stage)
        yield case(f'open, then the pulse at {stage}', SETUP + [S(2145, 'open'), PULSE], n + 1, stage=stage)
    yield case('open twice: the ghost already shown', SETUP + [S(2145, 'open'), S(2145, 'open')], n + 1, stage=10)
    yield case('open, hide, open', SETUP + [S(2145, 'open'), PULSE, S(2145, 'open')], n + 2, stage=10)
    yield case('search the closed coffin', SETUP + [S(2145, 'search')], n, stage=10)
    yield case('close the open coffin', SETUP + [S(15061, 'close')], n, stage=10)
    yield case('open the open coffin', SETUP + [S(15061, 'open')], n, stage=10)
    yield case('search the open coffin', SETUP + [S(15061, 'search')], n, stage=10)
    for coffin in (15052, 15053):
        for option in ('open', 'close', 'search'):
            yield case(f'{option} {coffin}', SETUP + [S(coffin, option)], n, stage=10)
    for stage in (0, 20, 30, 40, 100):
        yield case(f'search the altar at {stage}', SETUP + [S(15050, 'search')], n, stage=stage)
    yield case('search the altar at 30, full', SETUP + [S(15050, 'search')], n, stage=30, freeSlots=0)
    yield case('search the altar at 30, unregistered', SETUP + [S(15050, 'search')], n, stage=30, registered=False)
    for stage, w in [(40, {}), (40, {'inventory': {str(SKULL): 1}}), (40, {'bankItems': {str(SKULL): 1}}), (100, {}),
                     (20, {})]:
        yield case(f'search the spare altar at {stage} {sorted(w)}', SETUP + [S(15051, 'search')], n, stage=stage, **w)
    yield case('open the altar', SETUP + [S(15050, 'open')], n, stage=30)
    yield case('an option not put', SETUP + [S(2145, 'take')], None, stage=10)
    yield case('before registration', [RESET, S(2145, 'open')], None, stage=10)
    # The skull on the coffins.
    yield case('skull on the closed coffin', SETUP + [U(2145)], n, stage=40, inventory={str(SKULL): 1})
    for coffin in (15061, 15052):
        yield case(f'skull on {coffin}', SETUP + [U(coffin)], n, stage=40, inventory={str(SKULL): 1})
    yield case('skull on the open coffin, none held', SETUP + [U(15061)], n, stage=40)
    yield case('another item on the coffin', SETUP + [U(15061, AMULET)], None, stage=40)
    yield case('skull on another scenery', SETUP + [U(15050)], None, stage=40)
    yield case('drop the skull', SETUP + [DROP_SKULL], n, stage=40, inventory={str(SKULL): 1})
    yield case('drop another item', SETUP + [{'op': 'itemOption', 'id': AMULET, 'option': 'drop'}], None)
    # The dialogue after the coffin.
    yield case('the coffin and the ghost', SETUP + [REGISTER, S(2145, 'open'), TALK, H()], n + 3, stage=20, **WORN)
