"""Cases for lumbridge-sigmund-dialogue: what the original SigmundDialogue (Lumbridge) does, recorded by
oracle/lumbridge-sigmund-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the quest kit's `questClasses` (LostTribe,
registered through ClassScanner's QUEST branch), `questDefinitions` (Goblin Diplomacy and Rune Mysteries by their
constructor values) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an
option is its button).
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.SigmundDialogue'
QUEST = 'content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe'
NPC = 2082
TRIBE, GOBLIN, RUNE = 84, 20, 27

NEEDED_EVENTS = ['setAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def case(name, actions, sweep=None, tlt=0, gd=100, rm=100, registered=True, npc=NPC, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [npc])
    out['questClasses'] = [QUEST] if registered else []
    out['questDefinitions'] = [['GOBLIN_DIPLOMACY', GOBLIN, 19, 5, 62, 0, 1, 6],
                               ['RUNE_MYSTERIES', RUNE, 26, 1, 63, 0, 1, 6]]
    out['questStages'] = {str(TRIBE): tlt, str(GOBLIN): gd, str(RUNE): rm}
    return out, sweep


START = [REGISTER, TALK]
MENU = START + [H(1)]


def cases():
    yield case('greeting', START, 1)
    yield case('the options', MENU, 2)
    who = MENU + [O(2)]
    for n in range(5):
        yield case(f'who are you: {n} continues', who + [H(1)] * n, len(who) + n - 1 if n else len(who) - 1)
    quests = MENU + [O(1)]
    yield case('quests: asked', quests, len(quests) - 1)
    # The start: both quests complete and The Lost Tribe not started.
    for n in range(5):
        yield case(f'quests: the start, {n} continues', quests + [H(1)] * n, len(quests) + n - 1 if n else None)
    yield case('quests: the start, then talk again', quests + [H(1)] * 4 + [TALK, H(1)], len(quests) + 5)
    # Either requirement missing: the Duke's task.
    for gd, rm in [(0, 100), (100, 0), (50, 50), (100, 99)]:
        for n in range(4):
            yield case(f'quests: goblin {gd} rune {rm}, {n} continues', quests + [H(1)] * n,
                       len(quests) if n == 1 else None, gd=gd, rm=rm)
    # Started and not complete: "No, not right now." from the menu; complete: the requirements pass, hasStarted is
    # true, so the Duke's task.
    for tlt in (1, 10, 50, 99):
        yield case(f'stage {tlt}: what was it', START + [H(1), H(1)], 1, tlt=tlt)
    for tlt in (100, 101):
        yield case(f'stage {tlt}: quests', quests + [H(1)] * 3, len(quests), tlt=tlt)
        yield case(f'stage {tlt}: the greeting', START, 1, tlt=tlt)
    yield case('stage -1: quests', quests + [H(1)] * 3, len(quests), tlt=-1)
    yield case('the quest unregistered', quests + [H(1)] * 4, 1, registered=False)
    yield case('an unlisted button', MENU + [O(3), H(1)], 2)
    yield case('female', who + [H(1)] * 2, None, male=False)
    yield case('another sigmund id', START + [H(1)], 1, npc=2090)
