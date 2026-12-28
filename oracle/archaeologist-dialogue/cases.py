"""Cases for archaeologist-dialogue: what the original ArchaeologistDialogue (and the ArchaeologistDialogueFile it
opens) does, recorded by oracle/archaeologist-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, ...) plus the quest kit's
`questClasses` (DesertTreasure, registered through ClassScanner's QUEST branch), `questDefinitions` (the six quests
DesertTreasure.hasRequirements reads, base-only by their constructor values), `questStages` and the static `levels`
it reads. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its
button).
"""

CLASS = 'content.region.desert.quest.deserttreasure.ArchaeologistDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1918
INDEX = 45            # DesertTreasure's index
ETCHINGS = 4654
TRANSLATION = 4655

# The quests DesertTreasure.hasRequirements reads, by their constructor values.
PREREQS = [
    ['THE_DIG_SITE', 47, 46, 2, 131, 0, 1, 9],
    ['THE_TOURIST_TRAP', 123, 122, 2, 197, 0, 1, 30],
    ['TEMPLE_OF_IKOV', 121, 120, 1, 26, 0, 1, 80],
    ['PRIEST_IN_PERIL', 99, 98, 1, 302, 0, 1, 100],
    ['WATERFALL_QUEST', 65, 64, 1, 65, 0, 1, 10],
    ['TROLL_STRONGHOLD', 128, 127, 1, 317, 0, 1, 50],
]
# Slayer 10, Firemaking 50, Magic 50, Thieving 53.
LEVELS = {'18': 10, '11': 50, '6': 50, '17': 53}

NEEDED_EVENTS = ['staticLevel', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory', 'ContentAPI.removeItem',
                 'BookInterface.openBook', 'setVarbit']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, prereqs=100, levels=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [ETCHINGS, TRANSLATION])
    # DesertTreasure.updateVarps (from setQuestStage) asks whether the ring of visibility (4657, the ring slot) is worn.
    out.setdefault('equipSlots', {'4657': 12})
    out.setdefault('worn', {})
    out['questClasses'] = [QUEST] if registered else []
    out['questDefinitions'] = PREREQS
    stages = {str(INDEX): stage}
    for q in PREREQS:
        stages[str(q[1])] = prereqs
    out['questStages'] = stages
    out['levels'] = dict(LEVELS if levels is None else levels)
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    # Stage 0 without the requirements: each one missing alone, then none met.
    for skill, level in LEVELS.items():
        low = dict(LEVELS)
        low[skill] = level - 1
        yield case(f'stage 0: {skill} one level short', START + C(2), 2, levels=low)
    yield case('stage 0: the quests unfinished', START + C(2), 2, prereqs=99)
    yield case('stage 0: the quests unstarted, levels 1', START + C(3), None, prereqs=0,
               levels={k: 1 for k in LEVELS})
    yield from walk('stage 0 short', START, 3, (1,), prereqs=0)
    # Stage 0 with them: the menu and every path.
    yield from walk('stage 0', START, 2, (0, 1, 2))
    menu = START + C(2)
    yield from walk('what are you doing', menu + [O(1)], 4, (1, 4))
    yield from walk('who are you', menu + [O(3)], 7, (7,))
    yield from walk('nothing really', menu + [O(4)], 3, (2,))
    quests = menu + [O(2)]
    yield from walk('any quests', quests, 4, (4,))
    offer = quests + C(4)
    yield from walk('quest: no thanks', offer + [O(2)], 3, (2,))
    yield from walk('quest: yes', offer + [O(1)], 4, (0, 1, 3, 4))
    yield case('quest: yes, the stage already 1', offer + [O(1)] + C(3), len(offer) + 3, stage=0)
    yield case('the menu: an unlisted button', menu + [H(9)], len(menu))
    yield case('the quest menu: an unlisted button', offer + [H(9)], len(offer))
    # Stages 1 and 2: not delivered yet.
    for s in (1, 2):
        yield from walk(f'stage {s}', START, 4, (0, 3, 4) if s == 1 else (), stage=s)
    # Stage 3: the translation, missing and held.
    yield from walk('stage 3 no translation', START, 6, (1, 5), stage=3)
    held = dict(inventory={str(TRANSLATION): 1})
    yield from walk('stage 3 held', START, 4, (2, 4), stage=3, **held)
    menu3 = START + C(4)
    yield case('stage 3: read book', menu3 + [O(1)], len(menu3), stage=3, **held)
    yield case('stage 3: read book, then Continue', menu3 + [O(1), H(1)], None, stage=3, **held)
    yield from walk('stage 3: do not read', menu3 + [O(2)], 2, (0, 2), stage=3, **held)
    yield case('stage 3: an unlisted button', menu3 + [H(9)], len(menu3), stage=3, **held)
    # Stage 4: the partnership.
    yield from walk('stage 4', START, 18, (0, 18), stage=4)
    menu4 = START + C(18)
    yield from walk('stage 4: help', menu4 + [O(1)], 5, (5,), stage=4)
    refuse = menu4 + [O(2)]
    yield from walk('stage 4: refuse', refuse, 5, (5,), stage=4)
    again = refuse + C(5)
    yield from walk('stage 4: refuse, then help', again + [O(1)], 5, (5,), stage=4)
    yield from walk('stage 4: refuse twice', again + [O(2)], 3, (2, 3), stage=4)
    yield case('stage 4: help as a female', menu4 + [O(1)] + C(2), len(menu4) + 2, stage=4, male=False)
    # Stage 5, 6 to 8, and the stages no clause names.
    yield from walk('stage 5', START, 4, (3, 4), stage=5)
    for s in (6, 7, 8):
        yield from walk(f'stage {s}', START, 7, (6, 7) if s == 6 else (), stage=s)
    for s in (9, 10, 100, -1):
        yield case(f'stage {s}: no clause', START, 1, stage=s)
        yield case(f'stage {s}: no clause, then Continue', START + C(1), None, stage=s)
    # Without the quest registered.
    yield case('unregistered: stage 0', START + C(2), 1, registered=False)
    yield case('unregistered: the offer accepted', offer + [O(1)] + C(4), None, registered=False)
    # Opening with an NPC id, and with none.
    yield case('opened with an id', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [NPC]}], 1)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
