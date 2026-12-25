"""Cases for peer-the-seer-dialogue: what the original PeerTheSeerDialogue (PeerTheSeerDialogue.kt) does, recorded by
oracle/peer-the-seer-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, the inventory, the equipment, the bank)
plus the quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`;
`mathDraws` answers the predictions' Math.random (the prototype's seven draws at registration, then the instance's
seven), `kdraws` the riddle's Random.nextInt(0, 3), the `bank` flags `dumpFails` (the dialogue-dsl Harness.flag map) the banking spell's dumpContainer and `uim` the
Ultimate Ironman check. Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue is 1; an options button is 2, 3, 4: the
original's `when (buttonId)` reads 1, 2, 3).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.PeerTheSeerDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1288
INDEX = 64
CONTRACT, FORECAST = 3710, 3705
AXE, COINS = 1351, 995
BOOTS = [14571, 14572, 14573]

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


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
    out['attrs'] = attrs or {}
    out.setdefault('unstackable', [CONTRACT, FORECAST, AXE] + BOOTS)
    out.setdefault('stackable', [COINS])
    # inEquipment's reads: the boots' slot (FEET, 10) and what is worn there.
    out.setdefault('equipSlots', {str(b): 10 for b in BOOTS})
    out.setdefault('worn', {})
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # The open branches, in the original's order.
    yield case('not started', start + C(2), 2, stage=0)
    yield case('not started: the end', start + C(3), None, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('the contract', start + C(5), 3, inventory={str(CONTRACT): 1})
    yield case('the contract, no room', start + C(5), None, inventory={str(CONTRACT): 1}, room=0)
    yield case('the forecast', start + C(7), 2, inventory={str(FORECAST): 1})
    yield case('the contract and the forecast', start + C(1), None,
               inventory={str(CONTRACT): 1, str(FORECAST): 1})
    yield case('sigmundreturning', start + C(2), 1, attrs={'sigmundreturning': True})
    yield case('sigmundreturning mistyped', start + C(1), None, attrs={'sigmundreturning': 1})
    yield case('sigmund-steps 10: no stage 8', start + C(2), 1, attrs={'sigmund-steps': 10})
    yield case('sigmund-steps 9', start + C(8), 6, attrs={'sigmund-steps': 9})
    yield case('sigmund-steps 9: the end', start + C(9), None, attrs={'sigmund-steps': 9})
    yield case('sigmund-steps mistyped', start, 1, attrs={'sigmund-steps': True})
    started = {'PeerStarted': True}
    yield case('started with items', start + C(6), 3, attrs=started, inventory={str(AXE): 1})
    yield case('started with equipment', start + C(6), None, attrs=started, equipment={str(AXE): 1})
    yield case('started, nothing held', start + C(4), 2, attrs=started)
    yield case('started, nothing held: the end', start + C(5), None, attrs=started)
    yield case('started mistyped', start, 1, attrs={'PeerStarted': 1})
    yield case('the vote given', start + C(4), 2, attrs={'fremtrials:peer-vote': True})
    yield case('the vote given, not started', start + C(1), None, stage=0, attrs={'fremtrials:peer-vote': True})
    yield case('the vote mistyped', start, 1, attrs={'fremtrials:peer-vote': 'yes'})
    # The trial.
    trial = start + C(17)
    yield case('the trial: the lines', start + C(16), 4)
    yield case('the trial: the choice', trial, None)
    yield case('the trial: no', trial + [H(3)] + C(2), None)
    yield case('the trial: a third button', trial + [H(4), H(1)], None)
    for k in range(3):
        yield case(f'the trial: yes, riddle {k}', trial + [H(2)], None, kdraws=[k])
    yes = trial + [H(2)] + C(13)
    yield case('the trial: yes: the bank offer', yes, 3, kdraws=[1])
    yield case('the trial: yes: no banking', yes + [H(3)] + C(2), None)
    yield case('the trial: yes: bank, nothing held', yes + [H(2)] + C(1), None)
    yield case('the trial: yes: bank the items', yes + [H(2)] + C(1), 1,
               inventory={str(AXE): 2, str(COINS): 50}, equipment={str(AXE): 1})
    yield case('the trial: yes: bank, the spell fails', yes + [H(2)] + C(1), None,
               inventory={str(AXE): 1}, bank={"dumpFails": True})
    yield case('the trial: yes: a third button', yes + [H(4), H(1)], None)
    returning = start + C(7)
    yield case('started with items: bank them', returning + [H(2)] + C(1), None,
               attrs=started, inventory={str(COINS): 5})
    yield case('started with items: no', returning + [H(3)] + C(2), None, attrs=started, inventory={str(COINS): 5})
    # After the quest.
    done = {'fremennikname': 'Hlaf'}
    after = start + C(5)
    yield case('complete: the greeting', start + C(4), 3, stage=100, attrs=done)
    yield case('complete: no name', after, None, stage=100)
    yield case('complete: a prediction', after + [H(2)] + C(3), 2, stage=100, attrs=done,
               mathDraws=[0.5] * 14)
    for k, draw in enumerate([0.0, 0.2, 0.4, 0.6, 0.8, 0.99]):
        yield case(f'complete: prediction {k}', after + [H(2)] + C(3), None, stage=100, attrs=done,
                   mathDraws=[0.0] * 7 + [0.3, 0.6, 0.9, 0.1, 0.5, 0.75, draw])
    yield case('complete: the last draws high', after + [H(2)] + C(3), None, stage=100, attrs=done,
               mathDraws=[0.999] * 14)
    yield case('complete: nothing really', after + [H(3)] + C(2), None, stage=100, attrs=done)
    yield case('complete: a third button', after + [H(4), H(1)], None, stage=100, attrs=done)
    boots = {'10': [BOOTS[1], 1]}
    yield case('complete with sea boots', start + C(3), 3, stage=100, attrs=done, worn=boots)
    yield case('complete with sea boots: deposit', start + C(3) + [H(2)] + C(2), 2, stage=100, attrs=done,
               worn=boots)
    yield case('complete with sea boots: a prediction', start + C(3) + [H(3)] + C(3), None, stage=100, attrs=done,
               worn=boots, mathDraws=[0.25] * 14)
    yield case('complete with sea boots: nothing', start + C(3) + [H(4)] + C(2), None, stage=100, attrs=done,
               worn=boots)
    yield case('complete with sea boots: a fourth button', start + C(3) + [H(5), H(1)], None, stage=100,
               attrs=done, worn=boots)
    yield case('complete with sea boots, ultimate ironman', start + C(4), None, stage=100, attrs=done,
               worn=boots, bank={"uim": True})
    yield case('complete with the third boots', start + C(3), None, stage=100, attrs=done,
               worn={'10': [BOOTS[2], 1]})
    yield case('complete, the name mistyped', start + C(4), None, stage=100, attrs={'fremennikname': 3})
