"""Cases for sigmund-dialogue: what the original SigmundDialogue (SigmundDialogue.kt) does, recorded by
oracle/sigmund-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.SigmundDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1282
INDEX = 64
FLOWER, NOTE, BALLAD = 3698, 3709, 3699

NEEDED_EVENTS = ['setAttribute', 'removeAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItemOrDrop', 'openShop', 'getAmount']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
LOW = {str(s): 1 for s in range(24)}


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=10, attrs=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = []
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.setdefault('questPoints', 10)
    out.setdefault('levels', LOW)
    out['attrs'] = attrs or {}
    out.setdefault('questRandom', [0])
    # The promissory note takes a slot per unit (addItemOrDrop's size check; the kit has no item definitions).
    out.setdefault('unstackable', [NOTE])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start + C(1), 1, stage=0)
    yield case('not started: the end', start + C(4), None, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    offer = start + C(13)
    yield case('the trial: the offer', start + C(6), None)
    yield case('the trial: the choice', offer, None)
    yield case('the trial: yes', offer + [H(2)], len(offer))
    yield case('the trial: yes: the end', offer + [H(2)] + C(4), None)
    yield case('the trial: no', offer + [H(3)] + C(2), None)
    yield case('the trial: a third button', offer + [H(4), H(1)], None)
    yield case('the vote given: again', start + C(4), None, attrs={'fremtrials:sigmund-vote': True})
    yield case('sigmund-started', start + C(4), None, attrs={'sigmund-started': True})
    yield case('sigmund-started mistyped', start, 1, attrs={'sigmund-started': 3})
    yield case('sigmund-vote mistyped', start, 1, attrs={'fremtrials:sigmund-vote': 'yes'})
    lost = {'sigmundreturning': True, 'sigmund-started': True}
    yield case('returning, the goods lost', start + C(4), 4, attrs=lost)
    yield case('returning, the goods lost: the end', start + C(5), None, attrs=lost)
    yield case('returning, the goods lost, no room', start + C(4), None, attrs=lost, room=0)
    yield case('returning with the ballad', start + C(1), None, attrs=lost, inventory={str(BALLAD): 1})
    yield case('returning with the note', start + C(1), None, attrs=lost, inventory={str(NOTE): 1})
    vote = start + C(1)
    yield case('the flower', vote, 1, inventory={str(FLOWER): 1},
               attrs={'sigmund-steps': 13, 'sigmund-started': True, 'sigmundreturning': True})
    yield case('the flower: the vote', vote, 1, inventory={str(FLOWER): 1}, attrs={'fremtrials:votes': 3})
    yield case('the flower: the end', vote + C(1), None, inventory={str(FLOWER): 1}, attrs={'fremtrials:votes': 3})
    yield case('the flower: votes mistyped', vote, None, inventory={str(FLOWER): 1}, attrs={'fremtrials:votes': True})
    yield case('the flower at stage 0', start, 1, stage=0, inventory={str(FLOWER): 1})
    done = {'fremennikname': 'Jikkal'}
    yield case('complete: the menu', start + C(2), 1, stage=100, attrs=done)
    yield case('complete: the wares', start + C(2) + [H(2), H(1)], 4, stage=100, attrs=done)
    yield case('complete: the wares: the end', start + C(2) + [H(2), H(1), H(1)], None, stage=100, attrs=done)
    yield case('complete: nothing', start + C(2) + [H(3)] + C(2), None, stage=100, attrs=done)
    yield case('complete, a woman, no name', start + C(2) + [H(3)] + C(2), None, stage=100, male=False)
