"""Cases for sanfew-dialogue: what the original SanfewDialogue does, recorded by oracle/sanfew-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, male) plus the quest kit's
`questClasses` (DruidicRitual, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.asgarnia.taverley.dialogue.SanfewDialogue'
QUEST = 'content.region.asgarnia.taverley.quest.DruidicRitual'
NPC = 454
INDEX = 48            # DruidicRitual's index
MEATS = [522, 523, 524, 525]

NEEDED_EVENTS = ['contains', 'removeFire', 'update', 'newItem', 'male', 'setVarp']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', MEATS)
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def meats(*missing):
    return {str(m): 1 for m in MEATS if m not in missing}


def cases():
    start = [REGISTER, TALK]
    yield case('greeting', start, 1)
    # Not on the quest (or past it): nothing to say.
    for stage in [0, 5, 99, 100]:
        yield case(f'stage {stage}: nothing', start + C(2), 2 if stage in (0, 99) else None, stage=stage)
    yield case('the quest unregistered', start + [H(1)], 2, registered=False)
    # Stage 10: the ritual explained (stage 20), or not.
    yield case('stage 10: the options', start + [H(1)], 2, stage=10)
    yield case('stage 10: declined', start + [H(1), O(2)] + C(2), None, stage=10)
    ritual = start + [H(1), O(1)] + C(3)
    yield case('stage 10: the cauldron', ritual, len(ritual) - 1, stage=10)
    yield case('stage 10: the end', ritual + C(2), None, stage=10)
    # Stage 20: the meats checked (contains each in turn), missing or handed over.
    yield case('stage 20: asked', start + [H(1)], 2, stage=20)
    yield case('stage 20: none', start + C(2), 2, stage=20)
    for missing in MEATS:
        yield case(f'stage 20: without {missing}', start + C(2), 2, stage=20, inventory=meats(missing))
    yield case('stage 20: not yet', start + C(6), None, stage=20, inventory=meats(525))
    yield case('stage 20: all four', start + C(2), 2, stage=20, inventory=meats())
    yield case('stage 20: lad', start + C(3), 3, stage=20, inventory=meats())
    yield case('stage 20: lass', start + C(3), 3, stage=20, inventory=meats(), male=False)
    hand = start + C(5)
    yield case('stage 20: handed over', hand, len(hand) - 1, stage=20, inventory=meats())
    yield case('stage 20: the end', hand + C(2), None, stage=20, inventory=meats())
    # No NPC: open(null) fails at the first line.
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
