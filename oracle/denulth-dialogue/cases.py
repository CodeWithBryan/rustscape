"""Cases for denulth-dialogue: what the original DenulthDialogue and DenulthDialogueFile do, recorded by
oracle/denulth-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.burthorpe.dialogue.DenulthDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
NPC = 1060
INDEX = 44            # DeathPlateau's index
TROLL = 'content.region.asgarnia.burthorpe.quest.trollstronghold.TrollStronghold'
TS = 128              # TrollStronghold's index

NEEDED_EVENTS = ['setVarp', 'removeItem', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory']
ITEMS = dict(certificate=3114, map=3104, combination=3102, claws=3097, boots=3105, lamp=13227)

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


def case(name, actions, sweep=None, stage=0, registered=True, ts=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['bank'] = {'remove': out.pop('remove', True)}  # removeItem's answer
    out.setdefault('questRandom', [0])  # finish's jingle draw (unrecorded by the oracle)
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', list(ITEMS.values()))
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if ts is not None:  # Troll Stronghold registered too, at stage ts
        out['questClasses'] = out['questClasses'] + [TROLL]
        out['questStages'][str(TS)] = ts
    return out, sweep


def inv(**items):
    return {str(ITEMS[k]): v for k, v in items.items()}


def cases():
    start = [REGISTER, TALK]
    yield case('the quest unregistered', start + [H(1)], 2, registered=False)
    # Stages 0 to 4: the quest offered.
    for stage in [0, 4]:
        yield case(f'stage {stage}: greeting', start, 1, stage=stage)
        yield case(f'stage {stage}: topics', start + C(2), 2, stage=stage)
    for opt in [1, 2, 3]:
        yield case(f'offer: topic {opt}', start + C(2) + [O(opt)], 3)
        yield case(f'offer: topic {opt} on', start + C(2) + [O(opt)] + C(2), None)
    offer = start + C(2) + [O(1)] + C(6)
    for opt in [1, 2]:
        yield case(f'offer: path topic {opt}', offer + [O(opt)], len(offer))
        yield case(f'offer: path topic {opt} on', offer + [O(opt)] + C(2), None)
    brief = offer + [O(1)] + C(13)
    yield case('offer: accepted', brief, len(brief) - 1)
    yield case('offer: accepted, then talk', brief + C(1) + [TALK] + C(1), len(brief) + 2)
    # Stages 5 to 21: the reminder.
    for stage in [5, 21]:
        yield case(f'stage {stage}: hello', start, 1, stage=stage)
        for opt in [1, 2, 3, 4]:
            walk = start + C(1) + [O(opt)] + C(7)
            yield case(f'stage {stage}: topic {opt}', walk, 3, stage=stage)
            yield case(f'stage {stage}: topic {opt} on', walk, None, stage=stage)
    # Stage 22: the certificate.
    sign = start + C(13)
    yield case('stage 22: walk', sign, 11, stage=22)
    yield case('stage 22: the certificate', sign, len(sign) - 2, stage=22)
    yield case('stage 22: signed up', sign, len(sign) - 1, stage=22)
    yield case('stage 22: after', sign + C(1), None, stage=22)
    for name, items in [('lost', {}), ('held', inv(certificate=1))]:
        walk = start + C(5)
        yield case(f'stage 23: {name}', walk, 2, stage=23, inventory=items)
        yield case(f'stage 23: {name}, on', walk, len(walk) - 1, stage=23, inventory=items)
    # Stages 24 to 26: the map and the combination.
    both = inv(map=1, combination=1)
    for stage in [24, 26]:
        for name, items in [('nothing', {}), ('map', inv(map=1)), ('combination', inv(combination=1)), ('both', both)]:
            walk = start + C(5)
            yield case(f'stage {stage}: {name}', walk, 3, stage=stage, inventory=items)
            yield case(f'stage {stage}: {name}, on', walk + C(3), len(walk) + 1, stage=stage, inventory=items)
    done = start + C(15)
    for at in [10, 14, 15]:
        yield case(f'stage 24: finished {at}', done[:1 + at], at, stage=24, inventory=both)
    yield case('stage 24: finished, on', done + C(2), None, stage=24, inventory=both)
    yield case('stage 27: nothing', start + C(1), 1, stage=27)
    # Complete: Godric.
    yield case('complete: hello', start + C(2), 2, stage=100)
    for opt in [1, 2, 3]:
        walk = start + C(2) + [O(opt)] + C(6)
        yield case(f'complete: topic {opt}', walk, 3, stage=100)
        yield case(f'complete: topic {opt} on', walk, None, stage=100)
    godric = start + C(2) + [O(1)] + C(3)
    for opt in [1, 2]:
        yield case(f'complete: sorry topic {opt}', godric + [O(opt)] + C(2), len(godric), stage=100)
    help = godric + [O(2)] + C(1)
    for opt in [1, 2]:
        yield case(f'complete: help topic {opt}', help + [O(opt)] + C(2), len(help), stage=100)
        yield case(f'complete: help topic {opt} on', help + [O(opt)] + C(2), len(help) + 1, stage=100)
    yield from troll()
    yield from refused()
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
    yield case('no npc when complete', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=100)


def troll():
    """Troll Stronghold registered: Godric's quest started (stage 1), its file at stages 1 to 11 (the climbing boots
    owned or not) and at 12 (nothing said), and the completed quest's topics."""
    start = [REGISTER, TALK]
    help = start + C(2) + [O(1)] + C(3) + [O(2)] + C(1)
    for opt in [1, 2]:
        yield case(f'troll: help topic {opt}', help + [O(opt)] + C(2), len(help), stage=100, ts=0)
    yield case('troll: started, then talk', help + [O(1)] + C(1) + [TALK] + C(1), len(help) + 2, stage=100, ts=0)
    for ts in [1, 4, 7]:
        for name, items in [('no boots', {}), ('boots', {'3105': 1})]:
            yield case(f'troll {ts}: {name}', start + C(3), 1, stage=100, ts=ts, inventory=items)
            yield case(f'troll {ts}: {name}, on', start + C(3), 2, stage=100, ts=ts, inventory=items)
    for ts in [8, 10]:
        yield case(f'troll {ts}: prison', start + C(6), 3, stage=100, ts=ts)
        yield case(f'troll {ts}: prison, end', start + C(6), 6, stage=100, ts=ts)
    yield case('troll 11: freed', start + C(4), 2, stage=100, ts=11)
    yield case('troll 11: freed, end', start + C(4), 4, stage=100, ts=11)
    for ts in [12, 99]:
        yield case(f'troll {ts}: nothing', start + C(1), 1, stage=100, ts=ts)
    for opt in [1, 2, 3]:
        walk = start + C(2) + [O(opt)] + C(6)
        yield case(f'troll complete: topic {opt}', walk, 3, stage=100, ts=100)
    yield case('troll 5, death plateau not complete', start + C(2), 1, stage=10, ts=5)


def refused():
    """removeItem answering false: the map, then the combination."""
    start = [REGISTER, TALK]
    both = inv(map=1, combination=1)
    yield case('stage 24: map refused', start + C(5), 5, stage=24, inventory=both, remove=False)
    yield case('stage 24: map refused, on', start + C(6), None, stage=24, inventory=both, remove=False)
