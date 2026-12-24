"""Cases for skulgrimen-dialogue: what the original SkulgrimenDialogue (SkulgrimenDialogue.kt) does, recorded by
oracle/skulgrimen-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.SkulgrimenDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1303
INDEX = 64
FISH, BOWSTRING = 3703, 3702

NEEDED_EVENTS = ['gameSetAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem', 'openShop']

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
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not complete', start + C(1), 1)
    yield case('not complete: the end', start + C(2), None)
    yield case('complete: the shop', start + C(1), 1, stage=100, attrs={'fremennikname': 'Dalkir'})
    yield case('complete, no name', start + C(1), None, stage=100)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    string = {'sigmund-steps': 6}
    yield case('steps 6: the bowstring', start, 1, attrs=string)
    yield case('steps 6: the story', start + C(5), None, attrs=string)
    deal = start + C(11)
    yield case('steps 6: the deal', deal, len(deal) - 1, attrs=string)
    yield case('steps 6: the end', deal + C(1), None, attrs=string)
    yield case('steps 7: the fish', start + C(4), 1, attrs={'sigmund-steps': 7})
    yield case('sigmund returning', start + C(2), 1, attrs={'sigmundreturning': True, 'sigmund-steps': 7})
    yield case('the bowstring held', start + C(2), 1, inventory={str(BOWSTRING): 1}, attrs={'sigmundreturning': True})
    yield case('the fish', start + C(1), 1, inventory={str(FISH): 1}, room=1)
    yield case('the fish: the end', start + C(3), None, inventory={str(FISH): 1}, room=1)
    yield case('the fish: no room', start + C(2), None, inventory={str(FISH): 1}, room=0)
    yield case('the fish and the bowstring', start + C(2), None, inventory={str(FISH): 1, str(BOWSTRING): 1}, room=1)
    yield case('a woman', start + C(3), None, attrs=string, male=False)
