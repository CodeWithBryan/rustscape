"""Cases for rologarth-dialogue: what the original LordRologarthDialogue (and the LordRologarthDialogueFile it opens)
does, recorded by oracle/rologarth-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the quest kit's `questClasses`
(CreatureOfFenkenstrain, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the
dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue).
"""

CLASS = 'content.region.morytania.quest.creatureoffenkenstrain.LordRologarthDialogue'
QUEST = 'content.region.morytania.quest.creatureoffenkenstrain.CreatureOfFenkenstrain'
NPC = 1673
INDEX = 41  # CreatureOfFenkenstrain's index

SCOPE = (
    'content/region/morytania/quest/creatureoffenkenstrain/LordRologarthDialogue.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering CreatureOfFenkenstrain "
    "through ClassScanner's QUEST branch). Registration is ClassScanner's DIALOGUE branch (the no-argument "
    'constructor, init()); talking is DialogueInterpreter.open(id, npc) for each of the three ids. The cases walk '
    'every clause of the builder file (stage 6 to 7, stage 7, stages 8 and 100), stages no clause names, the quest '
    'unregistered, opening with an id or nothing, Continues past the end and failure sweeps. Not packet bytes, real '
    'interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['setVarp']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    yield from walk('stage 6', START, 21, (0, 7, 9, 20, 21), stage=6)
    yield from walk('stage 7', START, 7, (0, 6, 7), stage=7)
    yield from walk('stage 8', START, 5, (0, 5), stage=8)
    yield from walk('stage 100', START, 5, (), stage=100)
    for s in (0, 1, 5, 9, 99, -1):
        yield case(f'stage {s}: no clause', START, 1, stage=s)
        yield case(f'stage {s}: no clause, then Continue', START + C(1), None, stage=s)
    for npc in (1671, 1672):
        yield case(f'npc {npc}', [REGISTER, {'op': 'openId', 'key': npc, 'npc': 0}] + C(1), 1, npcs=[npc], stage=6)
    yield case('stage 6 as a female', START + C(3), None, stage=6, male=False)
    yield case('unregistered', START + C(1), 1, registered=False)
    yield case('opened with an id', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [NPC]}], 1, stage=7)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1, stage=7)
