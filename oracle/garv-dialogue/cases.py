"""Cases for garv-dialogue: what the original GarvDialogue (and the GarvDialogueFile it opens) does, recorded by
oracle/garv-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (HeroesQuest), `questDefinitions` (the quests its requirements read) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.inEquipment']

CLASS = 'content.region.asgarnia.burthorpe.quest.heroesquest.GarvDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest'
BASE = [['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7], ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6],
        ['MERLINS_CRYSTAL', 87, 86, 6, 14, 0, 1, 7], ['DRAGON_SLAYER', 18, 17, 2, 176, 0, 1, 10]]
NPC = 788
INDEX = 75            # HeroesQuest's index
B = '/save:quest:heroesquest-'
PG, BG = 'phoenix-gang', 'black-arm-gang'
UNSTACKABLE = [1584, 1165, 1125, 1077]

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n (from 1) of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, others=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', [])
    out.setdefault('questRandom', [0])
    out.setdefault('worn', {})
    out.setdefault('equipSlots', {'1165': 0, '1125': 4, '1077': 7})
    out['questClasses'] = [QUEST] if registered else []
    out['questDefinitions'] = BASE
    stages = {str(INDEX): stage}
    stages.update({str(k): v for k, v in (others or {}).items()})
    out['questStages'] = stages
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


ARMOUR = {'1165': 1, '1125': 1, '1077': 1}
SLOTS = {'1165': 0, '1125': 4, '1077': 7}


def dressed(worn=ARMOUR, **kw):
    return dict(worn=dict(worn), equipSlots=SLOTS, **kw)


def cases():
    for s in (0, 1, 2):
        yield from walk(f'stage {s}', START, 1, (0, 1) if s == 0 else (), stage=s)
        for n in (1, 2):
            yield from walk(f'stage {s}: topic {n}', START + C(1) + [O(n)], 2, (0, 1, 2) if s == 0 else (), stage=s)
    yield case('stage 0: an unlisted option', START + C(1) + [H(9)], 2)
    for s in (3, 4, 5, 6, 100):
        sw = (0, 1, 2, 3, 4) if s == 3 else ()
        yield from walk(f'stage {s}: undressed', START, 3, sw, stage=s)
        yield from walk(f'stage {s}: dressed, no papers', START, 4, sw, stage=s, **dressed())
        yield from walk(f'stage {s}: dressed, papers', START, 4, sw, stage=s, inventory={'1584': 1}, **dressed())
    for missing in ARMOUR:
        worn = {k: v for k, v in ARMOUR.items() if k != missing}
        yield from walk(f'stage 3: without {missing}', START, 3, (2,), stage=3, inventory={'1584': 1},
                        **dressed(worn=worn))
    for s in (7, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, registered=False)
