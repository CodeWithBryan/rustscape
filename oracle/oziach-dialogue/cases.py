"""Cases for oziach-dialogue: what the original OziachDialogue does, recorded by oracle/oziach-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, the containers' `inventory`, `room`: the
successful adds) plus the quest kit's `questClasses` (DragonSlayer, registered through ClassScanner's QUEST branch)
and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to: open(747, npc)), `openArgs` (the Trade
option's open(747, npc, true)), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.quest.dragonslayer.OziachDialogue'
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'
NPC = 747
INDEX = 18            # DragonSlayer's index
ELVARG_HEAD = 11279
VISAGE = 11286
SHIELD = 1540
COINS = 995

NEEDED_EVENTS = ['debug', 'containsItem', 'invAmount', 'remove', 'add', 'openShop', 'setVarp', 'addExperience',
                 'unhook']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
TRADE = {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, True]}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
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
    trade = [REGISTER, TRADE]
    yield case('the quest unregistered', talk, 1, registered=False)
    # Not started (and any stage no branch names): the fair day, the two options.
    yield case('stage 0: greeting', talk, 1)
    menu = talk + [H(1)]
    yield case('stage 0: the options', menu, 2)
    yield case('stage 0: not your friend', menu + [O(1)] + C(2), None)
    yield case('stage 0: a nice day', menu + [O(2)] + C(2), None)
    yield case('stage 0: trade', trade + C(2), 1)
    yield case('stage 5: greeting', menu, None, stage=5)
    # Stage 10: the quest given (setStage 15), or the coward's answer; the trade asks first.
    yield case('stage 10: greeting', talk, 1, stage=10)
    yield case('stage 10: the story', talk + C(9), None, stage=10)
    asked = talk + C(9)
    yield case('stage 10: fun', asked + [O(1)] + C(3), None, stage=10)
    given = asked + [O(1)] + C(4)
    yield case('stage 10: the quest given', given, len(given) - 1, stage=10)
    yield case('stage 10: the quest given: after', given + [H(1)], None, stage=10)
    yield case('stage 10: a coward', asked + [O(2)] + C(2), None, stage=10)
    yield case('stage 10: trade', trade + C(3), 1, stage=10)
    # Stages 15 to 40 by trade: not selling.
    for stage in (15, 20, 30, 40):
        yield case(f'stage {stage}: trade', trade + C(2), 1, stage=stage)
    # Stage 15: not yet.
    yield case('stage 15: talk', talk + C(4), 1, stage=15)
    # Stages 20 and 30: the question, then the end.
    for stage in (20, 30):
        yield case(f'stage {stage}: talk', talk + C(2), 1, stage=stage)
    # Stage 40: no head; the head given: finish.
    yield case('stage 40: no head', talk + C(3), 2, stage=40)
    yield case('stage 40: the head shown', talk + C(5), None, stage=40, inventory={str(ELVARG_HEAD): 1})
    done = talk + C(6)
    yield case('stage 40: finish', done, len(done) - 1, stage=40, inventory={str(ELVARG_HEAD): 2}, questRandom=[0])
    yield case('stage 40: finish: closed', done + [H(1)], None, stage=40, inventory={str(ELVARG_HEAD): 1}, questRandom=[1])
    # Stage 100: the shop, the topics, the visage and the shield.
    yield case('stage 100: greeting', talk, 1, stage=100)
    menu100 = talk + [H(1)]
    yield case('stage 100: the options', menu100, 2, stage=100)
    yield case('stage 100: the shop', menu100 + [O(1), H(1)], 3, stage=100)
    yield case('stage 100: not your friend', menu100 + [O(2), H(1)], None, stage=100)
    yield case('stage 100: a nice day', menu100 + [O(3), H(1)], None, stage=100)
    yield case('stage 100: another key', menu100 + [O(4)] + C(2), None, stage=100)
    yield case('stage 100: a fifth button', menu100 + [H(6), H(1)], None, stage=100)
    yield case('stage 100: trade', trade + [H(1), O(1), H(1)], 1, stage=100)
    visage = {str(VISAGE): 1}
    seen = talk + C(2)
    yield case('stage 100: the visage', seen, 1, stage=100, inventory=visage)
    shown = seen + [H(6)] + C(4)
    yield case('stage 100: the offer', shown + [H(1)], None, stage=100, inventory=visage)
    offer = shown + [H(1)]
    every = {str(VISAGE): 1, str(COINS): 1250000, str(SHIELD): 1}
    yield case('stage 100: the shield forged', offer + [O(1), H(1)], len(offer) + 1, stage=100, inventory=every,
               room=1)
    yield case('stage 100: the shield forged: the end', offer + [O(1)] + C(3), None, stage=100, inventory=every,
               room=1)
    yield case('stage 100: no anti-dragon shield', offer + [O(1)] + C(2), None, stage=100,
               inventory={str(VISAGE): 1, str(COINS): 1250000})
    yield case('stage 100: too few coins', offer + [O(1)] + C(2), None, stage=100,
               inventory={str(VISAGE): 1, str(COINS): 1249999, str(SHIELD): 1})
    yield case('stage 100: no thanks', offer + [O(2)] + C(2), None, stage=100, inventory=visage)
    yield case('stage 100: expensive', offer + [O(3)] + C(2), None, stage=100, inventory=visage)
    # The visage gone before the forge: the no-visage line (the option chosen at the menu).
    yield case('stage 100: the visage options', seen + [H(1)], None, stage=100, inventory=visage)
