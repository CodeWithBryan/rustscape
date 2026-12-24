"""Cases for mourner-ardougne-wall-dialogue: what the original MournerArdougneWallDialogue does, recorded by
oracle/mourner-ardougne-wall-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs) and its actions: `register` (the dialogue),
`openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerArdougneWallDialogue'
NPC = 719

NEEDED_EVENTS = []

START = [{'op': 'register', 'class': CLASS}, {'op': 'openId', 'key': NPC, 'npc': 0}]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def cases():
    for n in range(7):
        yield dict(name=f'greeting: {n} continues', npcs=[NPC], actions=START + C(n)), (len(START) + n - 1 if n in (0, 3, 6) else None)
    topics = START + C(6)
    for n in range(8):
        yield dict(name=f'the plague: {n} continues', npcs=[NPC], actions=topics + [O(1)] + C(n)), (len(topics) + n if n == 2 else None)
        yield dict(name=f'the symptoms: {n} continues', npcs=[NPC], actions=topics + [O(2)] + C(n)), (len(topics) + n if n == 3 else None)
    yield dict(name='thanks for the advice', npcs=[NPC], actions=topics + [O(3)] + C(2)), len(topics)
