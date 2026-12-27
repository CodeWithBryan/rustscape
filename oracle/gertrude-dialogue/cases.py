"""Cases for gertrude-dialogue: what the original GertrudeDialogue does, recorded by oracle/gertrude-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, freeSlots, draws) plus
the quest kit's `questDefinitions` (GERTRUDES_CAT from its constructor values, a base-only quest) and `questStages`,
and the content kit FamiliarManager's `familiar` ("none", "familiar", "pet") and `petItem`. Actions: `register` (the
dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.dialogue.GertrudeDialogue'
NPC = 780
INDEX = 67            # GertrudesCat's index
DEFINITION = ['GERTRUDES_CAT', 67, 66, 1, 180, 0, 1, 100]
COINS = 995
KITTENS = [1555, 1556, 1557, 1558, 1559, 1560, 7583]

NEEDED_EVENTS = ['hasFamiliar', 'hasPet', 'getFamiliar', 'petItemId', 'summon', 'setVarp', 'openComponent', 'jingle',
                 'RANDOM.nextInt']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', KITTENS)
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Stage 0: the story to the offer, then accepted (the start and the tab) or declined.
    yield case('not started: greeting', start, 1)
    story = start + C(7)
    yield case('not started: the offer', story, len(story) - 1)
    accept = story + [O(1)] + C(3)
    yield case('not started: accepted, the start', accept + [H()], len(accept))
    yield case('not started: accepted, after', accept + C(2), None)
    yield case('not started: declined', story + [O(2), H()], len(story))
    yield case('not started: declined, after', story + [O(2), H(), H()], None)
    # Each stage's lines to their end.
    for stage, steps, sweep in [(10, 6, 1), (20, 6, 1), (30, 8, 1), (40, 5, 1), (50, 1, 1)]:
        path = start + C(steps)
        yield case(f'stage {stage}', path, sweep, stage=stage)
        yield case(f'stage {stage}: after', path + [H()], None, stage=stage)
    # Stage 60: the hug, then the kitten given and the finish (the base Quest.finish), or a full inventory.
    hug = start + C(7)
    yield case('stage 60: the hug', start + C(2), 2, stage=60)
    yield case('stage 60: no room', hug + C(2), len(hug), stage=60, freeSlots=0)
    yield case('stage 60: no room, after', hug + C(3), None, stage=60, freeSlots=0)
    give = hug + C(3)
    yield case('stage 60: the kitten given', give, len(hug), stage=60, freeSlots=5)
    yield case('stage 60: the finish', give + [H()], len(give), stage=60, freeSlots=5, questRandom=[1])
    yield case('stage 60: after the finish', give + C(2), None, stage=60, freeSlots=5, questRandom=[1])
    # Stage 100: fine, or another kitten.
    yield case('complete: greeting', start + [H()], 1, stage=100)
    yield case('complete: fine', start + [H(), H(), O(1), H(), H()], 3, stage=100)
    more = start + [H(), H(), O(2)]
    for name, world in [('a kitten pet out', dict(familiar='pet', petItem=1557)),
                        ('the hell kitten out', dict(familiar='pet', petItem=7583)),
                        ('another pet out', dict(familiar='pet', petItem=12481)),
                        ('a familiar out', dict(familiar='familiar')),
                        ('a kitten held', dict(inventory={'1559': 1})),
                        ('a kitten banked', dict(bankItems={'1555': 1})),
                        ('no kitten', {})]:
        yield case(f'complete: {name}', more + [H()], len(more), stage=100, **world)
    offer = more + [H(), H()]
    yield case('complete: the price declined', offer + [O(2)], len(offer), stage=100)
    yield case('complete: no coins', offer + [O(1)], len(offer), stage=100, inventory={str(COINS): 99})
    yield case('complete: a familiar, no room', offer + [O(1)], len(offer), stage=100, inventory={str(COINS): 500},
               familiar='familiar', freeSlots=0)
    yield case('complete: a familiar, exactly 100 coins, no room', offer + [O(1)], len(offer), stage=100,
               inventory={str(COINS): 100}, familiar='familiar', freeSlots=0)
    buy = offer + [O(1), H(), H()]
    yield case('complete: yes please', offer + [O(1)], len(offer), stage=100, inventory={str(COINS): 100})
    yield case('complete: bought, summoned', buy + [H()], len(buy), stage=100, inventory={str(COINS): 150}, draws=[3])
    yield case('complete: bought beside a familiar', buy + [H()], len(buy), stage=100, inventory={str(COINS): 100},
               familiar='familiar', draws=[5])
    yield case('complete: bought, after', buy + C(2), None, stage=100, inventory={str(COINS): 100}, draws=[0])
    # A stage with no greeting, and the quest unregistered (stage 0 from the repository).
    yield case('stage 5: nothing said', start + [H()], 1, stage=5)
    yield case('the quest unregistered', start + [H()], 1, registered=False)
