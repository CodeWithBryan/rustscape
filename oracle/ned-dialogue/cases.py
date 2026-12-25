"""Cases for ned-dialogue: what the original NedDialogue (with NedDSDialogue and NedPARDialogue) does, recorded by
oracle/ned-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (`inventory`, `room`) plus the quest kit's
`questClasses` (DragonSlayer), `questDefinitions` (PRINCE_ALI_RESCUE, a base-only quest), `questStages` and the saved
quest data's `dsAttributes`. Actions: `register`, `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.quest.dragonslayer.NedDialogue'
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'
PAR = ['PRINCE_ALI_RESCUE', 24, 23, 3, 273, 0, 1, 110]
NPC = 743
DS, PAR_INDEX = 18, 24
COINS, WOOL, MAP = 995, 1759, 1538

NEEDED_EVENTS = ['dsAttribute', 'setDsAttribute', 'containsItem', 'remove', 'add', 'groundCreatePlayer',
                 'NedDiaryDialogue.handle']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, ds=0, par=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', [WOOL, MAP, 954, 2421])
    out['questClasses'] = [QUEST] if registered else []
    out['questDefinitions'] = [PAR] if registered else []
    out['questStages'] = {str(DS): ds, str(PAR_INDEX): par}
    return out, sweep


def cases():
    talk = [REGISTER, TALK]
    topics = talk + C(1)
    yield case('the quests unregistered: greeting', talk, 1, registered=False)
    yield case('greeting', talk, 1)
    # The topics at each stage: the Dragon Slayer topic at 20 and 30, Prince Ali Rescue's at 20 to 50.
    for ds in (0, 10, 20, 30, 40, 100):
        yield case(f'topics: dragon slayer {ds}', topics, None, ds=ds)
    for par in (10, 20, 30, 40, 50, 60):
        yield case(f'topics: prince ali {par}', topics, None, par=par)
    # Rope (the topic after the two quest topics, both hidden here: the first option).
    rope = topics + [O(1)] + C(6)
    yield case('rope: the price', rope, None)
    yield case('rope: bought', rope + [O(1)] + C(3), len(rope) + 2, inventory={str(COINS): 15}, room=1)
    yield case('rope: dropped', rope + [O(1)] + C(3), len(rope) + 2, inventory={str(COINS): 15}, room=0)
    yield case('rope: too few coins', rope + [O(1)] + C(3), len(rope) + 2, inventory={str(COINS): 14})
    yield case('rope: too dear', rope + [O(2)] + C(2), None)
    yield case('rope: get wool', rope + [O(3)] + C(2), None)
    yield case('rope: wool options', rope, len(rope) - 1, inventory={str(WOOL): 4})
    yield case('rope: made from wool', rope + [O(2)] + C(3), len(rope) + 2, inventory={str(WOOL): 4})
    yield case('rope: wool, bought', rope + [O(1)] + C(3), None, inventory={str(WOOL): 4, str(COINS): 15}, room=1)
    yield case('rope: wool, too dear', rope + [O(3)] + C(2), None, inventory={str(WOOL): 4})
    yield case('no thanks', topics + [O(2)] + C(1), None)
    yield case('the diary', topics + [O(3)] + C(1), len(topics))
    # Dragon Slayer at 20: hiring Ned, the ship.
    ds = topics + [O(1)]
    yield case('ds 20: hired, no ship', ds + C(10), None, ds=20)
    yield case('ds 20: hired: attribute set', ds + C(8), len(ds) + 7, ds=20)
    yield case('ds 20: already hired, no ship', ds + C(4), None, ds=20, dsAttributes=['ned'])
    yield case('ds 20: ship, not repaired', ds + C(6), len(ds) + 4, ds=20, dsAttributes=['ned', 'ship'])
    yield case('ds 20: ship repaired, no map', ds + C(9), len(ds) + 7, ds=20, dsAttributes=['ned', 'ship', 'repaired'])
    yield case('ds 20: map handed over', ds + C(11), len(ds) + 8, ds=20, dsAttributes=['ned', 'ship', 'repaired'],
               inventory={str(MAP): 1})
    yield case('ds 30: on board', ds + C(3), None, ds=30)
    # Both quest topics shown: Prince Ali Rescue's is the second option.
    par = topics + [O(2)]
    yield case('par: the options', par + C(1), None, ds=20, par=30)
    yield case('par: rope from the file', par + C(1) + [O(2)] + C(2), None, ds=20, par=30)
    yield case('par: no thanks', par + C(1) + [O(3)] + C(2), None, ds=20, par=30)
    wig = par + C(1) + [O(1)] + C(2)
    yield case('par: sweater', wig + [O(1)] + C(3), None, ds=20, par=30)
    yield case('par: shirt', wig + [O(3)] + C(3), None, ds=20, par=30)
    yield case('par: wig, later', wig + [O(2)] + C(2) + [O(2)] + C(2), None, ds=20, par=30)
    yield case('par: wig, no wool', wig + [O(2)] + C(2) + [O(1)] + C(2), None, ds=20, par=30)
    made = wig + [O(2)] + C(2) + [O(1)] + C(6)
    yield case('par: wig made', made, len(made) - 3, ds=20, par=30, inventory={str(WOOL): 3}, room=1)
    yield case('par: wig dropped', made, len(made) - 3, ds=20, par=30, inventory={str(WOOL): 3}, room=0)
