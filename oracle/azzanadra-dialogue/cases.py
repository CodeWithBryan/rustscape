"""Cases for azzanadra-dialogue: what the original AzzanadraDialogue (and the AzzanadraDialogueFile it opens) does,
recorded by oracle/azzanadra-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the quest kit's `questClasses`
(DesertTreasure) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle`
(Continue).
"""

UNSTACKABLE = []
STACKABLE = []

NEEDED_EVENTS = ['apiMessage', 'setSpellBook', 'spellBookUpdate', 'addExperience', 'setVarbit']

CLASS = 'content.region.desert.quest.deserttreasure.AzzanadraDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1971
INDEX = 45            # DesertTreasure's index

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


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', STACKABLE)
    # DesertTreasure.updateVarps (from setQuestStage) asks whether the ring of visibility (4657, the ring slot) is worn.
    out.setdefault('equipSlots', {'4657': 12})
    out.setdefault('worn', {})
    # Quest.finish's jingle draw, which the native host answers from the case (the oracle's draw is unseeded).
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    yield from walk('stage 10', START, 18, (0, 9, 17, 18), stage=10, skills={'6': 50}, levels={'6': 50})
    yield case('stage 10: the other id', [REGISTER, {'op': 'openId', 'key': 1970, 'npc': 0}], 1, stage=10,
               npcs=[1970])
    yield case('stage 10: unregistered', START + C(17), 18, stage=10, registered=False)
    yield case('stage 10: finished twice', START + C(17) + [TALK] + C(17), None, stage=10)
    for s in (0, 9, 11, 100, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
