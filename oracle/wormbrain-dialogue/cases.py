"""Cases for wormbrain-dialogue: what the original WormbrainDialogue does, recorded by
oracle/wormbrain-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, the containers' `inventory` and `bankItems`,
`room`: the successful adds) plus the quest kit's `questClasses` (DragonSlayer) and `questStages`. Actions:
`register`, `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.quest.dragonslayer.WormbrainDialogue'
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'
NPC = 745
INDEX = 18
PIECE = 1536
COINS = 995

NEEDED_EVENTS = ['containsItem', 'remove', 'add', 'groundCreatePlayer', 'discordOpenRSC', 'dmessage']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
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


def cases():
    talk = [REGISTER, TALK]
    yield case('the quest unregistered', talk, 1, registered=False)
    for stage in (0, 100):
        yield case(f'stage {stage}: greeting', talk, 1, stage=stage)
        yield case(f'stage {stage}: the topics', talk + C(1), 2, stage=stage)
        yield case(f'stage {stage}: in for', talk + C(1) + [O(1)] + C(6), None, stage=stage)
        yield case(f'stage {stage}: a zoo', talk + C(1) + [O(2)] + C(1), None, stage=stage)
    yield case('stage 20: the piece held', talk + C(1), 2, stage=20, inventory={str(PIECE): 1})
    yield case('stage 20: the piece banked', talk + C(2), None, stage=20, bankItems={str(PIECE): 1})
    asked = talk + C(4)
    yield case('stage 20: the price', asked, None, stage=20)
    offer = talk + C(5)
    yield case('stage 20: refused', offer + [O(1), H(1)], None, stage=20)
    deal = offer + [O(2)]
    yield case('stage 20: bought', deal + C(1), len(deal), stage=20, inventory={str(COINS): 10000}, room=1)
    yield case('stage 20: bought: the thanks', deal + C(3), None, stage=20, inventory={str(COINS): 10000}, room=1)
    yield case('stage 20: bought: dropped', deal + C(1), len(deal), stage=20, inventory={str(COINS): 10000}, room=0)
    yield case('stage 20: too few coins', deal + C(1), len(deal), stage=20, inventory={str(COINS): 9999})
