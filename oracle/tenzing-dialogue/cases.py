"""Cases for tenzing-dialogue: what the original TenzingDialogue and TenzingDialogueFile do, recorded by
oracle/tenzing-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.trollheim.dialogue.TenzingDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
NPC = 1071
INDEX = 44            # DeathPlateau's index

NEEDED_EVENTS = ['setVarp', 'removeItem', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory']
ITEMS = dict(coins=995, boots=3105, spiked=3107, bread=2309, trout=333, map=3104)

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
    out.setdefault('unstackable', [3105, 3107, 2309, 333, 3104])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def inv(**items):
    return {str(ITEMS[k]): v for k, v in items.items()}


def cases():
    start = [REGISTER, TALK]
    for stage in [0, 19, 30, 100]:
        yield case(f'stage {stage}: greeting', start, 1, stage=stage)
    yield case('the quest unregistered', start + [H(1)], 2, registered=False)
    yield case('sherpa: topics', start + C(2), 2)
    for opt in [1, 2, 3, 4, 5]:
        yield case(f'sherpa: topic {opt}', start + C(2) + [O(opt)], 3)
        yield case(f'sherpa: topic {opt} on', start + C(2) + [O(opt)] + C(2), None)
    buy = start + C(2) + [O(1)] + C(2)
    yield case('buy: the offer', buy, len(buy) - 1)
    yield case('buy: declined', buy + [O(2)] + C(1), None)
    yield case('buy: no coins', buy + [O(1)] + C(1), len(buy) + 1)
    yield case('buy: 5 coins', buy + [O(1)] + C(1), len(buy) + 1, inventory=inv(coins=5))
    yield case('buy: 12 coins', buy + [O(1)] + C(1), len(buy) + 1, inventory=inv(coins=12))
    yield case('buy: 100 coins', buy + [O(1)] + C(2), len(buy) + 1, inventory=inv(coins=100))
    yield case('buy: full', buy + [O(1)] + C(1), len(buy) + 1, inventory=inv(coins=100), freeSlots=0)
    # The file.
    for stage in [20, 21, 23, 24, 25, 29]:
        yield case(f'stage {stage}: the file', start, 1, stage=stage)
        yield case(f'stage {stage}: on', start + C(2), 2, stage=stage)
    yield case('stage 20: the errand', start + C(12), 12, stage=20)
    for opt in [1, 2]:
        yield case(f'stage 20: topic {opt}', start + C(12) + [O(opt)], 13, stage=20)
        walk = start + C(12) + [O(opt)] + C(2)
        yield case(f'stage 20: topic {opt} on', walk, len(walk) - 1, stage=20)
        yield case(f'stage 20: topic {opt} after', walk + C(1), None, stage=20)
    for stage in [21, 23]:
        for name, items in [('no boots', {}), ('boots', inv(boots=1)), ('spiked', inv(spiked=1))]:
            walk = start + C(5)
            yield case(f'stage {stage}: {name}', walk, 1, stage=stage, inventory=items)
            yield case(f'stage {stage}: {name}, the end', walk, len(walk) - 1, stage=stage, inventory=items)
            yield case(f'stage {stage}: {name}, after', walk + C(2), None, stage=stage, inventory=items)
    full = dict(spiked=1, bread=10, trout=10)
    for missing in [None, 'spiked', 'bread', 'trout', 'all']:
        items = {} if missing == 'all' else {k: v for k, v in full.items() if k != missing}
        walk = start + C(3)
        yield case(f'stage 24: without {missing}', walk, 2, stage=24, inventory=inv(**items))
        yield case(f'stage 24: without {missing}, on', walk + C(1), len(walk), stage=24, inventory=inv(**items))
    yield case('stage 24: 9 bread', start + C(3), 2, stage=24, inventory=inv(spiked=1, bread=9, trout=10))
    walk = start + C(13)
    for at in [3, 4, 5, 9, 12]:
        yield case(f'stage 24: handed over {at}', walk[:2 + at], 1 + at, stage=24, inventory=inv(**full))
    yield case('stage 24: after', walk + C(1), None, stage=24, inventory=inv(**full))
    for stage in [25, 29]:
        for name, items in [('no map', {}), ('map', inv(map=1))]:
            walk = start + C(5)
            yield case(f'stage {stage}: {name}', walk, 2, stage=stage, inventory=items)
            yield case(f'stage {stage}: {name}, on', walk + C(1), len(walk), stage=stage, inventory=items)
        for opt in [1, 2]:
            walk = start + C(2) + [O(opt)] + C(3)
            yield case(f'stage {stage}: lost topic {opt}', walk, 4, stage=stage, inventory=inv(map=1))
    yield from refused()
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
    yield case('no npc at stage 20', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=20)


def refused():
    """removeItem answering false."""
    start = [REGISTER, TALK]
    buy = start + C(2) + [O(1)] + C(2) + [O(1)] + C(1)
    yield case('buy: removal refused', buy, len(buy) - 1, inventory=inv(coins=100), remove=False)
    full = inv(spiked=1, bread=10, trout=10)
    for at in [3, 4]:
        yield case(f'stage 24: removal refused at {at}', start + C(at + 1), at + 1, stage=24, inventory=full, remove=False)
