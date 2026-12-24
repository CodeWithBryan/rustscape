"""Cases for bravek-dialogue: what the original BravekDialogue does, recorded by oracle/bravek-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`, `inventory`, `attrs`, ...) plus the
quest kit's `questClasses` (PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.BravekDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 711
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = ['ContentAPI.hasAnItem', 'ContentAPI.hasSpaceFor', 'ContentAPI.findLocalNPC', 'ContentAPI.animate', 'sendChat', 'newNpc', 'ContentAPI.freeSlots', 'setVarp']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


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
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


START = [REGISTER, TALK]


def walk(name, stage, depth, sweep_at=None, **world):
    """Talk at `stage`, then Continue `depth` times: one case per prefix, the last a Continue past the end. A prefix
    of length `sweep_at` (Continues) is swept."""
    for n in range(depth + 1):
        sweep = len(START) + n - 1 if n == sweep_at else None
        yield case(f'{name}: {n} continues', START + C(n), sweep, stage=stage, **world)


def cases():
    ITEMS = dict(unstackable=[1503, 1504, 1508])

    def last(name, actions, swept=True, **kw):
        return case(name, actions, len(actions) - 1 if swept else None, **kw)

    yield case('the quest unregistered', START + C(2), 1, registered=False)
    # Before stage 14: the hangover, its menus and the recipe.
    for s in (0, 13):
        yield last(f'stage {s}: goodbye', START + [H(1), O(2), H(1)], s == 0, stage=s)
    imp = START + [H(1), O(1), H(1)]
    yield last('important', imp, stage=12)
    yield last('important: goodbye', imp + [H(1), O(1), H(1)], False, stage=12)
    drink = imp + [H(1), O(2), H(1)]
    yield last('drink too much', drink, stage=12)
    yield last('drink: goodbye', drink + [H(1), O(1), H(1)], False, stage=12)
    yield last('drink: not the solution', drink + [H(1), O(3), H(1), H(1)], stage=12)
    yield last('drink: the cure', drink + [H(1), O(2), H(1)], False, stage=12, **ITEMS)
    cure = imp + [H(1), O(3), H(1)]
    yield last('the cure: the recipe', cure, stage=12, **ITEMS)
    yield last('the cure: the note shown', cure + [H(1)], stage=12, **ITEMS)
    yield last('the cure: the note taken', cure + [H(1), H(1)], stage=12, **ITEMS)
    yield last('the cure: then past the end', cure + [H(1), H(1), H(1)], False, stage=12, **ITEMS)
    yield last('the cure: no space', cure + [H(1), H(1)], stage=12, freeSlots=0, **ITEMS)
    yield last('the cure: the add fails', cure + [H(1), H(1)], stage=12, room=0, **ITEMS)
    yield last('the cure: an unlisted button', imp + [H(1), H(9), H(1)], False, stage=12)
    # Stage 14: waiting for the cure.
    yield from walk('stage 14 no cure', 14, 2, 0)
    CURE = dict(inventory={'1504': 1}, **ITEMS)
    yield from walk('stage 14 the cure', 14, 7, 2, **CURE)
    yield case('stage 14 the cure banked', START + C(3), None, stage=14, bankItems={'1504': 1}, **ITEMS)
    yield case('stage 14 the cure, Bravek not local', START + C(2), 3, stage=14, npcs=[3000], **CURE)
    yield case('stage 14 the cure, another Bravek', START + C(2), 3, stage=14, npcs=[711, 711], **CURE)
    # Stage 15 and after: the warrant.
    what = START + [H(1), H(1), H(1)]
    for s in (15, 16, 50):
        yield last(f'stage {s}: speak to them', what + [O(1), H(1)], s == 15, stage=s, **ITEMS)
    yield last('they will not listen', what + [O(3)], stage=15, **ITEMS)
    yield last('the warrant offered', what + [O(3), H(1)], stage=15, **ITEMS)
    yield last('the warrant', what + [O(3), H(1), H(1)], stage=15, **ITEMS)
    yield last('the warrant, no room', what + [O(3), H(1), H(1)], stage=15, freeSlots=0, **ITEMS)
    yield last('the warrant, the add fails', what + [O(3), H(1), H(1)], stage=15, room=0, **ITEMS)
    yield last('the warrant, past the end', what + [O(3), H(1), H(1), H(1)], False, stage=15, **ITEMS)
    people = what + [O(2), H(1)]
    yield last('all people say', people, stage=15, **ITEMS)
    yield last('all people say: not listen', people + [H(1), O(2), H(1), H(1)], False, stage=15, **ITEMS)
    interest = people + [H(1), O(1), H(1)]
    yield last('interest', interest, stage=15, **ITEMS)
    yield last('interest: talk to the mourners', interest + [H(1), O(2), H(1)], False, stage=15, **ITEMS)
    yield last('interest: not listen', interest + [H(1), O(3), H(1)], False, stage=15, **ITEMS)
    yield last('weak leader', interest + [H(1), O(1), H(1)], stage=15, **ITEMS)
    yield last('weak leader: the end', interest + [H(1), O(1), H(1), H(1), H(1)], False, stage=15, **ITEMS)
    # Cured: with the warrant, or the quest at 99 or done.
    yield from walk('stage 16 the warrant held', 16, 3, 1, inventory={'1503': 1}, **ITEMS)
    yield from walk('stage 16 no warrant', 16, 1, None, **ITEMS)
    yield from walk('stage 99', 99, 3, 0, **ITEMS)
    yield from walk('stage 100', 100, 3, None, **ITEMS)
    # Opened with an NPC id (`open(711, 711)`): a new NPC.
    yield case('opened with an id', [REGISTER, dict(op='openArgs', key=NPC, args=[711]), H(1), H(1)], 1, stage=14, **CURE)
    yield case('opened with null', [REGISTER, dict(op='openArgs', key=NPC, args=[None])], 1, stage=0)
    yield case('opened with a string', [REGISTER, dict(op='openArgs', key=NPC, args=['x'])], None, stage=0)
