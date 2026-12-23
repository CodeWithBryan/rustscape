"""Cases for drezel-dialogue: what the original DrezelDialogue does, recorded by oracle/drezel-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, unstackable) plus the quest kit's
`questClasses` (PriestInPeril, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.quest.priestinperil.DrezelDialogue'
QUEST = 'content.region.misthalin.quest.priestinperil.PriestInPeril'
NPC = 7690
INDEX = 99
MURKY, BLESSED = 2953, 2954

NEEDED_EVENTS = ['npcSetName', 'npcDefSetName', 'contains', 'containsItem', 'remove', 'add', 'username']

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


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [MURKY, BLESSED])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    yield case('stage 13: hello', START, 1, stage=13)
    for stage in [0, 12, 17, 100]:
        yield case(f'stage {stage}: the names only', START + C(1), 1 if stage == 0 else None, stage=stage)
    yield case('the quest unregistered', START, 1, registered=False)
    # Stage 13: to the options (the name line), the story or not, then yes or no.
    first = START + C(6)
    yield case('stage 13: the name', START + C(2), 3, stage=13)
    yield case('stage 13: options', first, len(first) - 1, stage=13)
    story = first + [O(1)] + C(24)
    yield case('stage 13: the story', first + [O(1)], len(first), stage=13)
    yield case('stage 13: the story told', story, len(story) - 1, stage=13)
    skip = first + [O(2)] + C(3)
    yield case('stage 13: no time', skip, len(skip) - 1, stage=13)
    for route, base in [('story', story), ('skip', skip)]:
        yes = base + [O(1)] + C(13)
        yield case(f'stage 13 {route}: yes', yes, len(yes) - 1 if route == 'story' else None, stage=13)
        yield case(f'stage 13 {route}: yes, the end', yes + C(1), len(yes) if route == 'story' else None, stage=13)
        no = base + [O(2)] + C(2)
        yield case(f'stage 13 {route}: no', no, len(no) - 1 if route == 'story' else None, stage=13)
    yield case('stage 13: no button', first + [H(5)], None, stage=13)
    # Stage 14: not yet.
    yield case('stage 14', START + C(7), 2, stage=14)
    yield case('stage 14: the end', START + C(8), None, stage=14)
    # Stage 15: the vampire; the murky water blessed, or not.
    yield case('stage 15: no water', START + C(2), 3, stage=15)
    yield case('stage 15: no water, the end', START + C(5), None, stage=15)
    yield case('stage 15: water', START + C(2), 3, stage=15, inventory={str(MURKY): 1})
    yield case('stage 15: blessed', START + C(4), 5, stage=15, inventory={str(MURKY): 1})
    yield case('stage 15: blessed already', START + C(2), None, stage=15, inventory={str(BLESSED): 1})
    yield case('stage 15: two waters', START + C(4), None, stage=15, inventory={str(MURKY): 2})
    # Stage 16: free (stage 17).
    yield case('stage 16', START + C(3), 4, stage=16)
    yield case('stage 16: after', START + C(3) + [TALK, H(1)], None, stage=16)
    # No NPC: setName on null fails.
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=13)
