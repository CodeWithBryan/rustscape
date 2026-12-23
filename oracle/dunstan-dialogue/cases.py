"""Cases for dunstan-dialogue: what the original DunstanDialogue and DunstanDialogueFile do, recorded by
oracle/dunstan-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.burthorpe.dialogue.DunstanDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
NPC = 1082
INDEX = 44            # DeathPlateau's index

NEEDED_EVENTS = ['setVarp', 'removeItem', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory', 'apiMessage']
ITEMS = dict(boots=3105, spiked=3107, bar=2351, certificate=3114)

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
    for stage in [0, 20, 25]:
        yield case(f'stage {stage}: greeting', start, 1, stage=stage)
        for opt in [1, 2]:
            walk = start + C(2) + [O(opt)] + C(6)
            yield case(f'stage {stage}: topic {opt}', walk, 3, stage=stage)
            yield case(f'stage {stage}: topic {opt} on', walk, None, stage=stage)
    son = start + C(13)
    yield case('stage 21: walk', son, 7, stage=21)
    yield case('stage 21: the deal', son, len(son) - 1, stage=21)
    yield case('stage 21: after', son + C(1), None, stage=21)
    yield case('stage 22', start + C(4), 3, stage=22)
    for name, items in [('none', {}), ('held', inv(certificate=1))]:
        walk = start + C(5)
        yield case(f'stage 23: {name}', walk, 3, stage=23, inventory=items)
        yield case(f'stage 23: {name}, on', walk, len(walk) - 1, stage=23, inventory=items)
    on = start + C(10)
    yield case('stage 23: on to the boots', on, len(on) - 1, stage=23, inventory=inv(certificate=1, boots=1, bar=1))
    for name, items in [('none', {}), ('boots', inv(boots=1)), ('bar', inv(bar=1)), ('both', inv(boots=1, bar=1))]:
        walk = start + C(4)
        yield case(f'stage 24: {name}', walk, 3, stage=24, inventory=items)
        yield case(f'stage 24: {name}, on', walk + C(6), len(walk), stage=24, inventory=items)
    made = start + C(10)
    for at in [5, 6, 8]:
        yield case(f'stage 24: made {at}', made[:1 + at], at, stage=24, inventory=inv(boots=1, bar=1))
    # Complete.
    for opt in [1, 2, 3, 4]:
        walk = start + C(2) + [O(opt)] + C(6)
        yield case(f'complete: topic {opt}', walk, 3, stage=100)
        yield case(f'complete: topic {opt} on', walk, None, stage=100)
    spikes = start + C(2) + [O(1)] + C(2)
    yield case('complete: icelands', spikes, len(spikes) - 1, stage=100)
    for opt in [1, 2]:
        for name, items in [('none', {}), ('boots', inv(boots=1)), ('bar', inv(bar=1)), ('both', inv(boots=1, bar=1))]:
            walk = spikes + [O(opt)] + C(4)
            yield case(f'complete: spikes topic {opt} {name}', walk, len(spikes) + 1, stage=100, inventory=items)
            yield case(f'complete: spikes topic {opt} {name} on', walk, len(walk) - 2, stage=100, inventory=items)
    yield from refused()
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
    yield case('no npc at stage 21', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=21)


def refused():
    """removeItem answering false."""
    start = [REGISTER, TALK]
    both = inv(boots=1, bar=1)
    yield case('stage 24: removal refused', start + C(5), 5, stage=24, inventory=both, remove=False)
    spikes = start + C(2) + [O(1)] + C(2) + [O(1)] + C(1)
    yield case('complete: removal refused', spikes, len(spikes) - 1, stage=100, inventory=both, remove=False)
