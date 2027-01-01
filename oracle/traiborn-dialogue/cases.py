"""Cases for traiborn-dialogue: what the original TraibornDialogue does, recorded by
oracle/traiborn-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room, ...) plus
the quest kit's `questClasses` (DemonSlayer, registered through ClassScanner's QUEST branch) and `questStages`.
Actions: `register` (Traiborn's dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button), `pulse`
(one run of the closet pulse the incantation submitted).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.demonslayer.TraibornDialogue'
QUEST = 'content.region.misthalin.varrock.quest.demonslayer.DemonSlayer'
NPC = 881
INDEX = 16            # DemonSlayer's index
KEY = 2399
BONES, OTHER_BONES = 526, 2530
ATTR = 'demon-slayer:traiborn'

NEEDED_EVENTS = ['add', 'remove', 'containsItem', 'submitPulse', 'sceneryAdd', 'sceneryRemove', 'faceLocation', 'face',
                 'animate', 'removeAttribute', 'setAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
PULSE = {'op': 'pulse', 'i': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [KEY, BONES, OTHER_BONES])
    out['attrs'] = dict(attrs or {})
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def default_walks(prefix, stage, opts):
    """handleDefault from its first options (`opts`: the prefix ends on them)."""
    yield case(f'{stage}: options', prefix, len(prefix) - 1, stage=stage)
    w = prefix + [O(1)]
    yield case(f'{stage}: thingummywut', w, len(w) - 1, stage=stage)
    w = prefix + [O(1)] + C(2)
    yield case(f'{stage}: thingummywut, the options', w, len(w) - 1, stage=stage)
    for o, n in [(1, 4), (2, 3)]:
        walk = w + [O(o)] + C(n)
        yield case(f'{stage}: thingummywut, option {o}', walk, len(w), stage=stage)
        if o == 1:
            for p in (1, 2):
                yield case(f'{stage}: cage, option {p}', walk + [O(p)] + C(2), len(walk), stage=stage)
            yield case(f'{stage}: cage, unknown', walk + [H(9)], len(walk), stage=stage)
    yield case(f'{stage}: thingummywut, unknown', w + [H(9)], len(w), stage=stage)
    w = prefix + [O(2)] + C(2)
    yield case(f'{stage}: wizard', w, len(w) - 1, stage=stage)
    for o in (1, 2):
        yield case(f'{stage}: wizard, option {o}', w + [O(o)] + C(2), len(w), stage=stage)
    yield case(f'{stage}: wizard, unknown', w + [H(9)], len(w), stage=stage)
    yield case(f'{stage}: unknown first option', prefix + [H(9)], len(prefix), stage=stage)


def cases():
    start = [REGISTER, TALK]
    # Stage 0: the thingummywut and the wizard.
    yield case('0: greeting', start, 1)
    yield from default_walks(start + C(1), 0, 2)
    # Stages whose greeting leads nowhere.
    for s in (10, 30, 100, 5):
        yield case(f'{s}: greeting', start, 1, stage=s)
        yield case(f'{s}: Continue does nothing', start + C(2), 2, stage=s)
    yield case('unregistered', start, 1, registered=False)
    # Stage 20: the key.
    yield case('20: options', start + C(1), 2, stage=20)
    yield case('20: options, the key held and banked', start + C(1), 2, stage=20, inventory={str(KEY): 1},
               bankItems={str(KEY): 1})
    yield case('20: options, the key held only', start + C(1), 2, stage=20, inventory={str(KEY): 1})
    menu = start + C(2)
    for o in (1, 2):
        yield case(f'20: default topic {o}', menu + [O(o)] + C(2), len(menu), stage=20)
    yield case('20: unknown topic', menu + [H(9)], len(menu), stage=20)
    key = menu + [O(3)]
    yield case('20: the key', key, len(key) - 1, stage=20)
    ritual = key + C(7)
    yield case('20: the ritual', ritual, len(ritual) - 1, stage=20)
    yield case('20: too bad', ritual + [O(1)] + C(2), len(ritual), stage=20)
    yield case('20: I will get bones', ritual + [O(2)] + C(2), len(ritual), stage=20)
    yield case('20: bones promised', ritual + [O(2)] + C(3), len(ritual) + 3, stage=20)
    yield case('20: unknown ritual option', ritual + [H(9)], len(ritual), stage=20)
    # Stage 20 with the attribute: the bones.
    b = {ATTR: True}
    yield case('20 bones: greeting', start, 1, stage=20, attrs=b)
    yield case('20 bones: none', start + C(2), 2, stage=20, attrs=b)
    yield case('20 bones: too few', start + C(2), 2, stage=20, attrs=b, inventory={str(BONES): 24})
    yield case('20 bones: attribute false', start, 1, stage=20, attrs={ATTR: False})
    for bones in (BONES, OTHER_BONES):
        inv = {str(bones): 25}
        yield case(f'20 bones {bones}: held', start + C(1), 1, stage=20, attrs=b, inventory=inv)
        rite = start + C(5)
        yield case(f'20 bones {bones}: the rhyme', rite, len(rite) - 1, stage=20, attrs=b, inventory=inv)
        hand = rite + C(1)
        yield case(f'20 bones {bones}: the key', hand, len(hand) - 1, stage=20, attrs=b, inventory=inv)
        yield case(f'20 bones {bones}: the pulse', hand + [PULSE] * 8, len(hand) + 5, stage=20, attrs=b, inventory=inv)
        yield case(f'20 bones {bones}: the pulse ends', hand + [PULSE] * 8, len(hand) + 7, stage=20, attrs=b,
                   inventory=inv)
        yield case(f'20 bones {bones}: thanks', hand + C(3), None, stage=20, attrs=b, inventory=inv)
    both = {str(BONES): 25, str(OTHER_BONES): 25}
    hand = start + C(6)
    yield case('20 bones: both kinds', hand + C(3), len(hand) - 1, stage=20, attrs=b, inventory=both)
    yield case('20 bones: full inventory', hand, len(hand) - 1, stage=20, attrs=b, inventory={str(BONES): 25}, room=0)
    yield case('close mid-way', start + C(2) + [{'op': 'close'}], 2, stage=20)
