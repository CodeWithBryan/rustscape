"""Cases for hetty-dialogue: what the original HettyDialogue and HettyWitchsPotionDialogue do, recorded by
oracle/hetty-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs) plus the quest kit's
`questClasses` (WitchsPotion, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register`
(the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button). `sweep` is
the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.rimmington.dialogue.HettyDialogue'
QUEST = 'content.region.asgarnia.rimmington.quest.witchpotion.WitchsPotion'
NPC = 307
INDEX = 31            # WitchsPotion's index
ONION, TAIL, MEAT, NEWT = 1957, 300, 2146, 221
ALL = {str(i): 1 for i in (ONION, TAIL, MEAT, NEWT)}

NEEDED_EVENTS = ['setVarp', 'removeItem', 'ContentAPI.inInventory']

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
    out.setdefault('unstackable', [ONION, TAIL, MEAT, NEWT])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started: the greeting and the two topics.
    yield case('not started: greeting', start, 1)
    yield case('not started: topics', start + C(1), 2)
    yield case('a witch', start + C(1) + [O(2)] + C(2), 3)
    yield case('a witch: the end', start + C(1) + [O(2)] + C(3), None)
    quest = start + C(1) + [O(1)] + C(2)
    yield case('a quest: the offer', quest, len(quest) - 1)
    yield case('the offer: declined', quest + [O(2)] + C(2), len(quest))
    yield case('the offer: accepted', quest + [O(1), H()], len(quest) + 1)
    accepted = quest + [O(1), H()]
    yield case('the file at stage 0', accepted + C(3), len(accepted) + 2)
    yield case('the file: the start', accepted + C(4), len(accepted) + 3)
    yield case('the file: after the start', accepted + C(5), None)
    magic = quest + [O(3)] + C(3)
    yield case('the magic question', magic, len(magic) - 1)
    yield case('the magic question: yes', magic + [O(1), H()], len(magic) + 1)
    yield case('the magic question: no', magic + [O(2)] + C(2), len(magic))
    yield case('the magic question: the dark arts', magic + [O(3)] + C(2), len(magic) + 1)
    yield case('the dark arts: the start', magic + [O(3)] + C(6), len(magic) + 6)
    yield case('the topics: another button', start + C(1) + [H(9), H()], 2)
    yield case('the offer: another button', quest + [H(9), H()], len(quest))
    # Stage 20: the ingredients.
    give = start + C(1)
    yield case('stage 20: greeting', start, 1, stage=20)
    yield case('stage 20: none held', give, 2, stage=20)
    yield case('stage 20: none held, the reminder', give + C(3), 3, stage=20)
    yield case('stage 20: none held, the end', give + C(4), None, stage=20)
    for held in [(ONION,), (ONION, TAIL, MEAT), (TAIL, MEAT, NEWT), (ONION, TAIL, NEWT), (ONION, MEAT, NEWT)]:
        yield case(f'stage 20: {held} held', give, 2, stage=20, inventory={str(i): 1 for i in held})
    yield case('stage 20: all held', give, 2, stage=20, inventory=ALL)
    yield case('stage 20: all held, passed', give + C(2), 3, stage=20, inventory=ALL)
    yield case('stage 20: all held, is it ready', give + C(3), 4, stage=20, inventory=ALL)
    yield case('stage 20: all held, removed', give + C(4), 5, stage=20, inventory=ALL)
    yield case('stage 20: all held, after', give + C(5), None, stage=20, inventory=ALL)
    yield case('stage 20: the removal fails', give + C(4), 5, stage=20, inventory=ALL, remove=False)
    yield case('stage 20: the removal fails, again', give + C(6), None, stage=20, inventory=ALL, remove=False)
    # Stage 40, a stage without its own branch, the quest complete.
    yield case('stage 40', start, 1, stage=40)
    yield case('stage 40: the end', start + C(1), None, stage=40)
    yield case('stage 10: no branch', start + C(2), 1, stage=10)
    yield case('stage 99', start, 1, stage=99)
    yield case('complete: greeting', start, 1, stage=100)
    yield case('complete: practising', start + C(2), 2, stage=100)
    yield case('complete: the end', start + C(3), None, stage=100)
    yield case('the quest unregistered', start + C(1), 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
