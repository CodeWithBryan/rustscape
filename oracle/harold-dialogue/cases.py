"""Cases for harold-dialogue: what the original HaroldDialogue and HaroldDialogueFile do, recorded by
oracle/harold-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.burthorpe.dialogue.HaroldDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
NPC = 1078
INDEX = 44            # DeathPlateau's index

NEEDED_EVENTS = ['setVarp', 'ContentAPI.removeItem', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory', 'apiMessage', 'setAttribute']
ITEMS = dict(ale=1905, blurberry=2064, premade=2028, iou=3103, combination=3102)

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
    out['bank'] = {'remove': out.pop('remove', True)}  # removeItem's answer
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', list(ITEMS.values()))
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def inv(**items):
    return {str(ITEMS[k]): v for k, v in items.items()}


def cases():
    start = [REGISTER, TALK]
    yield case('the quest unregistered', start + [H(1)], 2, registered=False)
    # Not on the quest: the plugin's own talk.
    for stage in [0, 9, 30]:
        yield case(f'stage {stage}: hello', start, 1, stage=stage)
        yield case(f'stage {stage}: talk', start + C(3), 3, stage=stage)
        yield case(f'stage {stage}: no ale', start + C(5), 4, stage=stage)
        yield case(f'stage {stage}: the ale', start + C(4), 4, stage=stage, inventory=inv(ale=1))
        yield case(f'stage {stage}: refused ale', start + C(4), 4, stage=stage, inventory=inv(ale=1), remove=False)
    # The file (and the plugin's talk after the file's first line).
    for stage in [10, 11, 12, 13, 14, 15, 16, 29]:
        yield case(f'stage {stage}: the file', start, 1, stage=stage)
        yield case(f'stage {stage}: on', start + C(2), 2, stage=stage)
    for stage in [10, 11]:
        walk = start + C(6)
        yield case(f'stage {stage}: walk', walk, len(walk) - 1, stage=stage)
        yield case(f'stage {stage}: after', walk + C(1), None, stage=stage)
    for name, items in [('no ale', {}), ('ale', inv(ale=1))]:
        walk = start + C(4)
        yield case(f'stage 12: {name}', walk, len(walk) - 1, stage=12, inventory=items)
    yield case('stage 12: the ale given', start + C(4), 5, stage=12, inventory=inv(ale=1), attrs={'/save:deathplateau:haroldMoney': 50})
    for stage in [13, 14]:
        for opt in [1, 2, 3]:
            # Stage 13's gamble stops before the wager (refused by the port).
            walk = start + C(2) + [O(opt)] + C(1 if (stage, opt) == (13, 2) else 3)
            yield case(f'stage {stage}: topic {opt}', walk, 3, stage=stage)
            yield case(f'stage {stage}: topic {opt} on', walk, len(walk) - 1, stage=stage)
    blur = start + C(2) + [O(3)] + C(3)
    for name, items in [('none', {}), ('special', inv(blurberry=1)), ('premade', inv(premade=1))]:
        yield case(f'stage 13: blurberry {name}', blur + C(1), len(blur), stage=13, inventory=items)
    yield case('stage 13: blurberry refused', blur + C(1), len(blur), stage=13, inventory=inv(blurberry=1), remove=False)
    yield case('stage 13: the wager asked', start + C(2) + [O(2)] + C(1), 4, stage=13)
    for stage in [15, 16, 29]:
        for name, items in [('nothing', {}), ('iou', inv(iou=1)), ('combination', inv(combination=1))]:
            walk = start + C(4)
            yield case(f'stage {stage}: {name}', walk, 2, stage=stage, inventory=items)
            yield case(f'stage {stage}: {name}, on', walk, len(walk) - 1, stage=stage, inventory=items)
        held = inv(iou=1, combination=1)
        for opt in [1, 2, 3]:
            walk = start + C(3) + [O(opt)] + C(3)
            yield case(f'stage {stage}: topic {opt}', walk, 4, stage=stage, inventory=held)
            yield case(f'stage {stage}: topic {opt} on', walk, len(walk) - 1, stage=stage, inventory=held)
        ale = start + C(3) + [O(2)] + C(1)
        for name, items in [('no ale', {}), ('ale', inv(ale=1))]:
            yield case(f'stage {stage}: {name}', ale + C(1), len(ale), stage=stage, inventory=dict(held, **items))
    yield case('jump stage', start + C(1), 1, stage=13, attrs={'deathplateau:jumpStage': 10})
    yield case('jump stage at 15', start, 1, stage=15, attrs={'deathplateau:jumpStage': 20})
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
    yield case('no npc at stage 10', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=10)
