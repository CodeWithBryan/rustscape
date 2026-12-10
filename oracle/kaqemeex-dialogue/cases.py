"""Cases for kaqemeex-dialogue: what the original KaqemeexDialogue does, recorded by
oracle/kaqemeex-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, the flags `master` (Skillcape.isMaster) and
`skillcape` (Skillcape.purchase) in `bank`) plus the quest kit's `questClasses` (DruidicRitual, registered through
ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`
(the quest's close event: the NPC and `true`), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.asgarnia.taverley.dialogue.KaqemeexDialogue'
QUEST = 'content.region.asgarnia.taverley.quest.DruidicRitual'
NPC = 455
INDEX = 48            # DruidicRitual's index

NEEDED_EVENTS = ['skillcapeMaster', 'skillcapePurchase', 'openComponent', 'jingle', 'ContentAPI.rewardXP',
                 'closeChatbox', 'setVarp']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
LESSON = {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, True]}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, master=False, cape=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    flags = {'master': master}
    if cape is not None:
        flags['skillcape'] = cape
    out['bank'] = flags
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started: the greeting, the three topics.
    yield case('greeting', start, 1)
    menu = start + C(2)
    yield case('not started: the topics', menu, 2)
    yield case('not started: the quest unregistered', start + [H(1)], 2, registered=False)
    who = menu + [O(1)] + C(4)
    yield case('who are you', who, None)
    yield case('who are you: the end', who + [H(1)], None)
    built = menu + [O(3)] + C(5)
    yield case('did you build this', built, None)
    # The quest offered, declined or accepted (start: stage 10).
    offer = menu + [O(2)] + C(4)
    yield case('the quest offered', offer, None)
    yield case('the quest declined', offer + [O(2)] + C(2), None)
    accept = offer + [O(1), H(1)]
    yield case('the quest accepted', accept, len(accept) - 1)
    yield case('the quest accepted: the end', accept + C(2), None)
    # Stage 10: the reminder.
    yield case('stage 10: the reminder', start + C(3), 2, stage=10)
    # Started, between the stages: the topics without the quest, the skillcape for a master.
    yield case('stage 20: the topics', start + C(2), 2, stage=20)
    yield case('stage 20: who are you', start + C(2) + [O(1)] + C(4), None, stage=20)
    yield case('stage 20: did you build this', start + C(2) + [O(2)] + C(5), None, stage=20)
    yield case('stage 20: master', start + C(2), 2, stage=20, master=True)
    # Stage 99: the reward (end, then finish: the reward screen, the experience, the chatbox closed).
    # questRandom: Quest.finish's jingle draw, which the native host answers from the case (the oracle's is unseeded).
    yield case('stage 99: the word from Sanfew', start + [H(1)], 2, stage=99)
    reward = start + C(2)
    yield case('stage 99: the finish', reward, len(reward) - 1, stage=99, questRandom=[0])
    yield case('stage 99: the finish, unregistered', start + C(2), None, stage=99, registered=False)
    # After the quest: the greeting, the topics, the skillcape bought, refused or declined.
    yield case('complete: the greeting', start + C(2), 2, stage=100)
    yield case('complete: the topics', start + C(3), 3, stage=100)
    yield case('complete: master topics', start + C(3), 3, stage=100, master=True)
    yield case('complete: who are you', start + C(3) + [O(1)] + C(4), None, stage=100)
    yield case('complete: did you build this', start + C(3) + [O(2)] + C(5), None, stage=100)
    cape = start + C(3) + [O(1)] + C(2)
    yield case('master: who are you', start + C(3) + [O(2)] + C(4), None, stage=100, master=True)
    yield case('master: did you build this', start + C(3) + [O(3)] + C(5), None, stage=100, master=True)
    yield case('master: the price', cape, None, stage=100, master=True)
    yield case('master: bought', cape + [O(1), H(1)], len(cape) + 1, stage=100, master=True, cape=True)
    yield case('master: bought, the end', cape + [O(1), H(1), H(1)], None, stage=100, master=True, cape=True)
    yield case('master: refused', cape + [O(1), H(1), H(1)], None, stage=100, master=True, cape=False)
    yield case('master: declined', cape + [O(2)], None, stage=100, master=True)
    # Started and a master from stage 1 (stage 800 straight away).
    yield case('stage 20: master, the price', start + C(2) + [O(1)], None, stage=20, master=True)
    # The close event's dialogue: the Herblore lesson.
    lesson = [REGISTER, LESSON]
    yield case('the lesson: opened', lesson, 1, stage=100)
    yield case('the lesson', lesson + C(14), None, stage=100)
    yield case('the lesson: the end', lesson + C(15), None, stage=100)
    # No NPC: open(null) sets a null npc; the next line fails.
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H(1), H(1)], None)
