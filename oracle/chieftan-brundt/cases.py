"""Cases for chieftan-brundt: what the original ChieftanBrundt (ChieftanBrundtDialogue.kt) does, recorded by
oracle/chieftan-brundt/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the containers' `inventory`,
`bankItems`, `equipment`, `room`) plus the quest kit's `questDefinitions` (base-only quests by their constructor values: The Fremennik Trials
and, for the seal, Lunar Diplomacy's quests), `questStages`,
`questPoints`, `levels` and the kit's `kdraws` (Random.Default's draws: the Fremennik name's prefix and suffix).
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.ChieftanBrundt'
# FremennikTrials by its constructor values, a base-only quest: the class's package is not its folder's, which the
# kit's provenance cannot map; its own journal and finish are the quests corpus's (oracle/quests).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1294
INDEX = 64             # FremennikTrials' index
MAP, REPORT, SEAL = 3701, 3708, 9083

NEEDED_EVENTS = ['setVarp', 'kotlinRandomRange', 'gameSetAttribute', 'removeAttribute', 'containsItem', 'jingle']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}

# Lunar Diplomacy's requirements met: its quests' classes as base-only definitions at stage 100 (Shilo Village has no
# class: its own requirements, Jungle Potion and Druidic Ritual, are read instead) and every skill high.
LUNAR_DEFINITIONS = [
    ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6],
    ['RUNE_MYSTERIES', 27, 26, 1, 63, 0, 1, 6],
    ['JUNGLE_POTION', 81, 80, 1, 175, 0, 1, 12],
    ['DRUIDIC_RITUAL', 48, 47, 4, 80, 0, 3, 4],
]
LUNAR_STAGES = {'83': 100, '27': 100, '81': 100, '48': 100}
HIGH = {str(s): 99 for s in range(24)}
LOW = {str(s): 1 for s in range(24)}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, stages=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = []
    out['questDefinitions'] = ([DEFINITION] if registered else []) + out.get('questDefinitions', [])
    out['questStages'] = dict({str(INDEX): stage}, **(stages or {}))
    out.setdefault('questPoints', 10)
    out.setdefault('levels', LOW)
    out['attrs'] = attrs or {}
    # Quest.finish's jingle draw, which the native host answers from the case (the oracle's draw is unseeded and
    # recorded without its value); unused by the cases that never finish.
    out.setdefault('questRandom', [0])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started: the greeting and the four topics.
    yield case('stage 0: greeting', start, 1)
    menu = start + [H(1)]
    yield case('stage 0: the topics', menu, 2)
    yield case('stage 0: what is this place', menu + [O(1)] + C(2), None)
    yield case('stage 0: what is this place: round again', menu + [O(1)] + C(3), None)
    yield case('stage 0: why will no-one talk', menu + [O(2)] + C(7), None)
    yield case('stage 0: why will no-one talk: round again', menu + [O(2)] + C(8), None)
    yield case('stage 0: nice hat', menu + [O(4)] + C(1), None)
    yield case('stage 0: nice hat: the end', menu + [O(4)] + C(2), 4)
    offer = menu + [O(3)] + C(3)
    yield case('stage 0: the quest: the choice', offer, None)
    yield case('stage 0: not interested', offer + [O(2), H(1)], None)
    yield case('stage 0: interested', offer + [O(1)] + C(8), None)
    accept = offer + [O(1)] + C(8)
    yield case('stage 0: too complicated', accept + [O(2)] + C(2), None)
    yield case('stage 0: too complicated: the end', accept + [O(2)] + C(3), None)
    begin = accept + [O(1)] + C(2)
    yield case('stage 0: the quest started', begin, len(begin) - 1)
    yield case('stage 0: the quest started: the end', begin + [H(1)], None)
    yield case('stage 0: the quest started, a woman', begin, len(begin) - 1, male=False)
    yield case('stage 0: unregistered quest', start, 1, registered=False)
    yield case('stage 0: a fifth topic button', menu + [O(5), H(1)], None)
    # Sigmund's trade chain: the map, the report, the trade item, steps 5 and 4.
    yield case('the hunting map', start + C(1), 1, inventory={str(MAP): 1}, room=1)
    yield case('the hunting map: the end', start + C(2), None, inventory={str(MAP): 1}, room=1)
    yield case('the hunting map: no room', start + C(1), None, inventory={str(MAP): 1}, room=0)
    yield case('the report', start + C(2), 1, inventory={str(REPORT): 1})
    yield case('the map and the report', start, 1, inventory={str(MAP): 1, str(REPORT): 1})
    yield case('sigmund returning', start + C(2), 1, stage=1, attrs={'sigmundreturning': True})
    yield case('sigmund steps 5', start + C(3), 1, stage=1, attrs={'sigmund-steps': 5})
    tax = start + C(10)
    yield case('sigmund steps 4: the tax break', tax, len(tax) - 1, stage=1, attrs={'sigmund-steps': 4})
    yield case('sigmund steps 4: the end', tax + C(1), None, stage=1, attrs={'sigmund-steps': 4})
    yield case('sigmund steps 3, no votes', start, 1, stage=1, attrs={'sigmund-steps': 3})
    # The votes: none (0), one, three to six, seven, two (no branch), unset (no branch).
    yield case('no votes', start + C(3), 1, stage=1, attrs={'fremtrials:votes': 0})
    yield case('no votes: the end', start + C(4), None, stage=1, attrs={'fremtrials:votes': 0})
    yield case('one vote', start + C(4), 1, stage=1, attrs={'fremtrials:votes': 1})
    for votes in (3, 6):
        yield case(f'{votes} votes', start + C(5), 1, stage=1, attrs={'fremtrials:votes': votes})
    yield case('two votes: nothing said', start + C(1), 1, stage=1, attrs={'fremtrials:votes': 2})
    yield case('votes unset: nothing said', start + C(1), 1, stage=1)
    yield case('votes at stage 0', start, 1, stage=0, attrs={'fremtrials:votes': 7})
    # Seven votes: the welcome, the name (two draws), the attributes cleaned up and the finish.
    seven = {'fremtrials:votes': 7, 'fremtrials:manni-vote': True, 'PeerStarted': True, 'riddlesolved': True}
    welcome = start + C(2)
    yield case('seven votes: the welcome', welcome, len(welcome) - 1, stage=1, attrs=seven, kdraws=[3, 16])
    named = welcome + C(1)
    yield case('seven votes: the name given', named, len(named) - 1, stage=1, attrs=seven, kdraws=[3, 16])
    yield case('seven votes: the quest finished', named + C(1), len(named), stage=1, attrs=seven, kdraws=[14, 0])
    yield case('seven votes: after the finish', named + C(2), None, stage=1, attrs=seven, kdraws=[0, 5],
               questPoints=40)
    yield case('seven votes, a woman', named + C(1), None, stage=1, attrs=seven, kdraws=[7, 8], male=False)
    # After the quest: the five topics, by name.
    done = {'fremennikname': 'Sigvald'}
    talk = start + [H(1)]
    yield case('done: the topics', talk, 1, stage=100, attrs=done)
    yield case('done: name unset', talk, 1, stage=100)
    yield case('done: hello', talk + [O(1)] + C(2), None, stage=100, attrs=done)
    yield case('done: hello, a woman', talk + [O(1)] + C(2), None, stage=100, attrs=done, male=False)
    yield case('done: quests', talk + [O(2)] + C(2), None, stage=100, attrs=done)
    yield case('done: nice hat', talk + [O(3)] + C(2), None, stage=100, attrs=done)
    history = talk + [O(4)] + C(2)
    yield case('done: the histories', history, None, stage=100, attrs=done)
    yield case('done: Koschei', history + [O(1)] + C(16), None, stage=100, attrs=done)
    yield case('done: the north', history + [O(2)] + C(10), None, stage=100, attrs=done)
    yield case('done: the outerlanders', history + [O(3)] + C(19), None, stage=100, attrs=done)
    yield case('done: nothing', history + [O(4)] + C(2), None, stage=100, attrs=done)
    seal = talk + [O(5)] + C(4)
    yield case('done: the seal refused', seal, len(seal) - 1, stage=100, attrs=done)
    yield case('done: the seal refused: the end', seal + C(1), None, stage=100, attrs=done)
    lunar = dict(stage=100, attrs=done, questDefinitions=LUNAR_DEFINITIONS, stages=LUNAR_STAGES, levels=HIGH,
                 questPoints=200)
    yield case('done: the seal given', seal + C(1), len(seal) - 1, room=1, **lunar)
    yield case('done: the seal given: the end', seal + C(2), len(seal), room=1, **lunar)
    yield case('done: the seal held', seal, len(seal) - 1, bankItems={str(SEAL): 1}, **lunar)
    yield case('done: the seal worn', seal, None, equipment={str(SEAL): 1}, **lunar)
    # Lifecycle: not registered, closed mid-way.
    yield case('not registered', [TALK], 0)
    yield case('closed then continue', menu + [{'op': 'close'}, H(1)], None)
