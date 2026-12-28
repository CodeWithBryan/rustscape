"""Cases for doric-dialogue: what the original DoricDialogue and DoricDoricsQuestDialogue do, recorded by
oracle/doric-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs, serverName) plus the quest
kit's `questClasses` (DoricsQuest, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.falador.dialogue.DoricDialogue'
QUEST = 'content.region.asgarnia.falador.quest.doricsquest.DoricsQuest'
NPC = 284
INDEX = 17            # DoricsQuest's index
CLAY, COPPER, IRON, PICKAXE, COINS = 434, 436, 440, 1265, 995
ALL = {str(CLAY): 6, str(COPPER): 4, str(IRON): 2}
CALM = 'pre-dq:doric-calm'
ANGRY = 'pre-dq:doric-angy-count'
HI = 'pre-dq:said-hi'

NEEDED_EVENTS = ['setVarp', 'removeItem', 'ContentAPI.inInventory', 'ContentAPI.addItemOrDrop', 'cutscene.start',
                 'itemZoom', 'openComponent']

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
    out.setdefault('questRandom', [0])  # finish's jingle draw
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', [CLAY, COPPER, IRON, PICKAXE])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    topics = start + C(1)
    # Not started: the greeting and the topics (the rude one until the cutscene has calmed him).
    yield case('not started: greeting', start, 1)
    yield case('not started: topics', topics, 2)
    yield case('calm: topics', topics, 2, attrs={CALM: True})
    # The anvils and the whetstone: the Doric's Quest file at 10 and 20.
    anvils = topics + [O(1), H()]
    yield case('anvils: the file', anvils, len(anvils) - 1)
    yield case('anvils: the choice', anvils + C(1), len(anvils))
    yield case('anvils: declined', anvils + C(1) + [O(2), H(), H()], len(anvils) + 1)
    yield case('anvils: declined, the end', anvils + C(1) + [O(2), H(), H(), H()], None)
    accept = anvils + C(1) + [O(1), H()]
    yield case('anvils: accepted', accept, len(accept) - 1)
    yield case('anvils: the start', accept + C(1), len(accept))
    yield case('anvils: the start, the pickaxe held', accept + C(1), len(accept), inventory={str(PICKAXE): 1})
    yield case('anvils: the start, no room', accept + C(1), len(accept), freeSlots=0)
    yield case('anvils: after the start', accept + C(2), None)
    whet = topics + [O(2), H()]
    yield case('whetstone: the file', whet, len(whet) - 1)
    yield case('whetstone: accepted', whet + C(1) + [O(1), H(), H()], len(whet) + 2)
    yield case('calm: the whetstone', topics + [O(2), H()], 3, attrs={CALM: True})
    # Rude: the count, then the cutscene at ten.
    yield case('rude', topics + [O(3), H()], 3)
    yield case('rude: the reply', topics + [O(3), H(), H()], 4)
    yield case('rude: counted', topics + [O(3), H(), H()], 4, attrs={ANGRY: 4})
    yield case('rude: the end', topics + [O(3), H(), H(), H()], None, attrs={ANGRY: 4})
    yield case('rude: the tenth time', topics + [O(3), H(), H()], 4, attrs={ANGRY: 10})
    yield case('rude: past ten', topics + [O(3), H(), H()], 4, attrs={ANGRY: 11})
    # The landscape and the pickaxes.
    yield case('landscape', topics + [O(4), H(), H()], 4)
    yield case('landscape: the end', topics + [O(4), H(), H(), H()], None)
    yield case('calm: landscape', topics + [O(3), H(), H()], 4, attrs={CALM: True})
    yield case('what he makes', topics + [O(5), H(), H()], 4, serverName='2009scape')
    yield case('what he makes: on', topics + [O(5), H()] + C(4), 6, serverName='2009scape')
    yield case('what he makes: the end', topics + [O(5), H()] + C(5), None, serverName='2009scape')
    yield case('calm: what he makes', topics + [O(4), H(), H()], 4, attrs={CALM: True}, serverName='Gielinor')
    # Stage 10: the materials.
    yield case('stage 10: greeting', start, 1, stage=10)
    yield case('stage 10: none held', start + C(1), 2, stage=10)
    yield case('stage 10: some held', start + C(1), 2, stage=10, inventory={str(CLAY): 6, str(COPPER): 3, str(IRON): 2})
    yield case('stage 10: no iron', start + C(1), 2, stage=10, inventory={str(CLAY): 6, str(COPPER): 4})
    yield case('stage 10: the advice', start + C(2), 3, stage=10)
    yield case('stage 10: the topics', start + C(3), 4, stage=10)
    yield case('stage 10: where', start + C(3) + [O(1), H(), H()], 5, stage=10)
    yield case('stage 10: where, the end', start + C(3) + [O(1), H(), H(), H()], None, stage=10)
    yield case('stage 10: right back', start + C(3) + [O(2), H()], 5, stage=10)
    yield case('stage 10: all held', start + C(1), 2, stage=10, inventory=ALL)
    yield case('stage 10: thanks', start + C(2), 3, stage=10, inventory=ALL)
    yield case('stage 10: the finish', start + C(3), 4, stage=10, inventory=ALL, attrs={'doric-angy-count': 2})
    yield case('stage 10: the finish, no room', start + C(3), 4, stage=10, inventory=ALL, freeSlots=0)
    yield case('stage 10: after the finish', start + C(4), None, stage=10, inventory=ALL)
    yield case('stage 10: the removal fails', start + C(3), 4, stage=10, inventory=ALL, remove=False)
    yield case('stage 10: the removal fails, again', start + C(5), None, stage=10, inventory=ALL, remove=False)
    yield case('stage 50: the file', start + C(1), 2, stage=50)
    # Complete: the metalworking, with and without the hello passed on.
    yield case('complete: greeting', start, 1, stage=100)
    yield case('complete: on', start + C(2), 2, stage=100)
    yield case('complete: no hello', start + C(3), 3, stage=100)
    yield case('complete: no hello, after', start + C(4), None, stage=100)
    yield case('complete: the hello', start + C(3), 3, stage=100, attrs={HI: True})
    yield case('complete: the thanks', start + C(4), 4, stage=100, attrs={HI: True})
    yield case('complete: after the thanks', start + C(5), None, stage=100, attrs={HI: True})
    yield case('the quest unregistered', start + C(1), 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
