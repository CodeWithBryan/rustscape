"""Cases for fred-the-farmer-dialogue: what the original FredTheFarmerDialogue and SSFredTheFarmerDialogue do, recorded
by oracle/fred-the-farmer-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs) plus the quest kit's
`questClasses` (SheepShearer, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register`
(the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button). `sweep` is
the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.FredTheFarmerDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.sheepshearer.SheepShearer'
NPC = 758
INDEX = 28            # SheepShearer's index
SHEARS, WOOL, BALL, COINS = 1735, 1737, 1759, 995
DELIVERED = '/save:sheep-shearer:num-balls-of-wool-delivered'
PENGUIN = '/save:sheep-shearer:is-penguin-sheep-sheared'

NEEDED_EVENTS = ['setVarp', 'removeItem', 'ContentAPI.amountInInventory', 'ContentAPI.inInventory',
                 'ContentAPI.setAttribute', 'ContentAPI.addItemOrDrop', 'openComponent']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, remove=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['bank'] = {'remove': remove}  # removeItem's answer
    out.setdefault('questRandom', [0])  # finish's jingle draw (unrecorded by the oracle)
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', [SHEARS, WOOL, BALL])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started (and complete): the greeting, then the topics (the quest topic only at stage 0).
    yield case('not started: greeting', start, 1)
    yield case('not started: topics', start + C(1), 2)
    yield case('complete: topics', start + C(1), 2, stage=100)
    yield case('complete: something to kill', start + C(1) + [O(1), H(), H()], 3, stage=100)
    yield case('complete: lost', start + C(1) + [O(2), H(), H()], 3, stage=100)
    yield case('not started: something to kill', start + C(1) + [O(2), H(), H()], 3)
    yield case('not started: lost', start + C(1) + [O(3), H(), H()], 3)
    yield case('the quest unregistered', start + C(1), 2, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    # The quest topic: the file at stage 0.
    ask = start + C(1) + [O(1), H()]
    yield case('the quest topic: the file opens', ask, len(ask) - 1)
    offer = ask + C(2)
    yield case('the offer', offer, len(offer) - 1)
    yield case('the offer: not exciting', offer + [O(2), H(), H()], len(offer))
    thing = offer + [O(3)] + C(4)
    yield case('the offer: the thing', thing, len(thing) - 1)
    yield case('the thing: worried', thing + [O(2)] + C(3), len(thing))
    accept = offer + [O(1), H()]
    yield case('accepted: the start', accept, len(accept) - 1)
    yield case('the thing: accepted', thing + [O(1), H()], len(thing) + 1)
    shear = accept + [H()]
    # Know how to shear: spinning, expert or not.
    know = shear + [O(1), H(), H()]
    yield case('knows: expert', know + [O(1)] + C(3), len(know))
    yield case('knows: cannot spin', know + [O(2)] + C(5), len(know))
    # Don't know: shears held or not.
    dont = shear + [O(2), H()]
    yield case('does not know: shears held', dont, len(dont) - 1, inventory={str(SHEARS): 1})
    held = dont + C(4)
    yield case('shears held: cannot spin', held + [O(1)] + C(5), len(held), inventory={str(SHEARS): 1})
    yield case('shears held: expert', held + [O(2)] + C(3), len(held), inventory={str(SHEARS): 1})
    yield case('does not know: no shears', dont, len(dont) - 1)
    none = dont + C(8)
    yield case('no shears: cannot spin', none + [O(1)] + C(5), len(none))
    yield case('no shears: expert', none + [O(2)] + C(3), len(none))
    # Stage 10: the wool asked after (the penguin sheep sheared or not).
    yield case('stage 10: greeting', start, 1, stage=10)
    yield case('stage 10: none held, none spun', start + C(4), 2, stage=10)
    yield case('stage 10: wool held', start + C(4), 3, stage=10, inventory={str(WOOL): 3}, attrs={DELIVERED: 4})
    yield case('stage 10: wool held, after', start + C(5), None, stage=10, inventory={str(WOOL): 3})
    yield case('stage 10: none held, after', start + C(5), None, stage=10)
    for balls, delivered, remove, sweep in [(5, None, True, 3), (5, 4, True, 3), (20, None, True, 3), (25, 3, True, None),
                                            (3, 17, True, 3), (2, 19, True, None), (4, 2, False, 3)]:
        attrs = {DELIVERED: delivered} if delivered is not None else {}
        world = dict(stage=10, inventory={str(BALL): balls}, attrs=attrs, remove=remove)
        give = start + C(3)
        yield case(f'stage 10: {balls} balls, {delivered} given, removed {remove}', give, sweep, **world)
        yield case(f'stage 10: {balls} balls, {delivered} given, removed {remove}: on', give + C(4), None, **world)
    yield case('stage 10: the penguin sheep', start + C(1), 1, stage=10, attrs={PENGUIN: True})
    yield case('stage 10: the penguin sheep, back', start + C(1) + [O(1)] + C(3), 3, stage=10, attrs={PENGUIN: True},
               inventory={str(BALL): 1})
    yield case('stage 10: the thing seen', start + C(1) + [O(2)] + C(11), 3, stage=10, attrs={PENGUIN: True})
    yield case('stage 10: the thing seen, after', start + C(1) + [O(2)] + C(12), None, stage=10, attrs={PENGUIN: True})
    yield case('stage 10: the penguin attribute an Integer', start, 1, stage=10, attrs={PENGUIN: 1})
    # Stage 90: the finish (the coins added, or dropped with a full inventory).
    yield case('stage 90: greeting', start, 1, stage=90)
    yield case('stage 90: the finish', start + C(1), 2, stage=90, attrs={DELIVERED: 20, PENGUIN: True})
    yield case('stage 90: the finish, no room', start + C(1), 2, stage=90, freeSlots=0)
    yield case('stage 90: after the finish', start + C(2), None, stage=90)
    # A stage between 1 and 99 the file has no branch for: the begin-quest lines again.
    yield case('stage 50: the file', start + C(2), 2, stage=50)
