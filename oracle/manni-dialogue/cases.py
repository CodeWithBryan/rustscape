"""Cases for manni-dialogue: what the original ManniDialogue (ManniDialogue.kt) does, recorded by
oracle/manni-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.ManniDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1286
INDEX = 64
COCKTAIL, TOKEN, LOWKEG, KEG, BEER = 3707, 3706, 3712, 3711, 1917

NEEDED_EVENTS = ['setAttribute', 'submitPulse', 'containsItem', 'ContentAPI.removeItem', 'ContentAPI.addItem']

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
    out.setdefault('unstackable', [COCKTAIL, TOKEN, LOWKEG, KEG, BEER])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start + C(2), 2, stage=0)
    yield case('not started: the end', start + C(3), None, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('no open argument', [REGISTER, dict(op='openArgs', key=NPC, args=[])], 1)
    menu = start + C(9)
    yield case('the trial: the first lines', start + C(4), None)
    yield case('the trial: the choice', menu, None)
    yield case('the trial: no', menu + [H(3)] + C(2), None)
    yield case('the trial: a third button', menu + [H(4), H(1)], None)
    yes = menu + [H(2)]
    yield case('the trial: yes: accepted', yes + C(2), len(yes) + 1)
    yield case('the trial: yes: the end', yes + C(3), None)
    acc = {'fremtrials:manni-accepted': True}
    yield case('accepted, no keg', start + C(1), 1, attrs=acc)
    yield case('accepted with the keg', start + C(1), 1, attrs=acc, inventory={str(KEG): 1})
    yield case('accepted with the low-alcohol keg', start + C(1), None, attrs=acc, inventory={str(LOWKEG): 1})
    contest = start + C(1) + [H(2)] + C(2)
    yield case('the contest', contest, len(contest) - 1, attrs=acc, inventory={str(KEG): 1})
    yield case('the contest, the kegs mixed', contest, None, attrs=dict(acc, **{'fremtrials:keg-mixed': True}),
               inventory={str(KEG): 1})
    yield case('the contest, keg-mixed mistyped', contest, None, attrs=dict(acc, **{'fremtrials:keg-mixed': 1}),
               inventory={str(KEG): 1})
    yield case('the contest with a null NPC', [REGISTER, dict(op='openArgs', key=NPC, args=[None])] + C(1) + [H(2)] + C(2),
               None, attrs=acc, inventory={str(KEG): 1})
    yield case('the contest with a string argument', [REGISTER, dict(op='openArgs', key=NPC, args=['x'])] + C(1) + [H(2)] + C(2),
               None, attrs=acc, inventory={str(KEG): 1})
    yield case('the contest: not ready', start + C(1) + [H(3)] + C(1), None, attrs=acc, inventory={str(KEG): 1})
    yield case('the contest: a third button', start + C(1) + [H(4), H(1)], None, attrs=acc, inventory={str(KEG): 1})
    yield case('accepted mistyped', start + C(1), None, attrs={'fremtrials:manni-accepted': 2})
    yield case('the vote given', start + C(1), 1, attrs={'fremtrials:manni-vote': True})
    done = {'fremennikname': 'Jikkal'}
    yield case('complete: the beer', start + C(1), 1, stage=100, attrs=done)
    yield case('complete: the end', start + C(3), None, stage=100)
    yield case('complete: name mistyped', start + C(1), None, stage=100, attrs={'fremennikname': 4})
    yield case('steps 11: the chain', start + C(12), 12, attrs={'sigmund-steps': 11})
    yield case('steps 11: the end', start + C(13), None, attrs={'sigmund-steps': 11})
    yield case('steps 12', start + C(2), None, attrs={'sigmund-steps': 12})
    yield case('steps mistyped', start, 1, attrs={'sigmund-steps': 'x'})
    yield case('returning', start + C(2), None, attrs={'sigmundreturning': True})
    yield case('the cocktail', start + C(1), 1, inventory={str(COCKTAIL): 1})
    yield case('the cocktail: the end', start + C(7), None, inventory={str(COCKTAIL): 1})
    yield case('the token', start + C(6), None, inventory={str(TOKEN): 1})
