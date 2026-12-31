"""Cases for boy-dialogue-plugin: what the original BoyDialoguePlugin does, recorded by
oracle/boy-dialogue-plugin/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory) plus the quest kit's
`questClasses` (WitchsHouse, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register`
(the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button). `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.taverley.quest.witchshouse.BoyDialoguePlugin'
QUEST = 'content.region.asgarnia.taverley.quest.witchshouse.WitchsHouse'
NPC = 895
INDEX = 124           # WitchsHouse's index
BALL = 2407

NEEDED_EVENTS = ['debug', 'remove', 'addExperience']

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
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    ball = {'inventory': {str(BALL): 1}}
    # Not started.
    yield case('not started: greeting', start, 1)
    yield case('the sob', start + C(1), 2)
    yield case('the options', start + C(2), 2)
    yield case('leaving', start + C(2) + [O(2)], 3)
    yield case('leaving: the sniff', start + C(2) + [O(2)] + C(1), 3)
    yield case('leaving: the end', start + C(2) + [O(2)] + C(2), None)
    ask = start + C(2) + [O(1)]
    yield case('the matter', ask, 3)
    yield case('the ball asked for', ask + C(1), 4)
    yield case('the offer', ask + C(2), 5)
    yield case('refused', ask + C(2) + [O(2)], 6)
    yield case('refused: meany', ask + C(2) + [O(2)] + C(1), 7)
    yield case('refused: crying', ask + C(2) + [O(2)] + C(2), 8)
    yield case('refused: the end', ask + C(2) + [O(2)] + C(3), None)
    yield case('accepted', ask + C(2) + [O(1)], 6)
    yield case('accepted: thanks and the start', ask + C(2) + [O(1)] + C(1), 7)
    yield case('accepted: the end', ask + C(2) + [O(1)] + C(2), 8)
    yield case('accepted: talk again', ask + C(2) + [O(1)] + C(2) + [TALK], 9)
    yield case('not started, holding a ball', start, None, **ball)
    yield case('a stage below 10, not started', start, None, stage=5)
    # During the quest.
    yield case('stage 10: no ball', start, 1, stage=10)
    yield case('stage 10: not yet', start + C(1), 2, stage=10)
    yield case('stage 10: in the shed', start + C(2), 2, stage=10)
    yield case('stage 10: the end', start + C(3), None, stage=10)
    yield case('stage 10: the ball', start, 1, stage=10, **ball)
    yield case('the ball given', start + C(1), 2, stage=10, **ball)
    yield case('the ball not removed', start + C(1), None, stage=10, remove=False, **ball)
    yield case('thank you', start + C(2), 3, stage=10, **ball)
    yield case('the finish', start + C(3), 3, stage=10, **ball)
    yield case('after the finish', start + C(4), None, stage=10, **ball)
    yield case('after the finish: talk again', start + C(4) + [TALK], 5, stage=10, **ball)
    yield case('a mid stage', start + C(2), None, stage=50)
    # Afterwards.
    yield case('stage 100: busy', start, 1, stage=100)
    yield case('stage 100: the end', start + C(1), None, stage=100)
    yield case('stage 101', start, None, stage=101)
    yield case('stage 100 with the ball', start + C(1), None, stage=100, **ball)
    # The quest unregistered: getQuest answers null.
    yield case('unregistered', start, 1, registered=False)
