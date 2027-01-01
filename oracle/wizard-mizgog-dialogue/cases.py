"""Cases for wizard-mizgog-dialogue: what the original WizardTowerPlugin.WizardMizgogDialogue does, recorded by
oracle/wizard-mizgog-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, room, objects, ...) plus the quest
kit's `questClasses` (ImpCatcher, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (Mizgog's dialogue, the nested class), `openId` (Talk-to), `handle` (Continue; an option is its button),
`pulse` (one run of the pulse the hand-in submitted: ImpCatcher.finish).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.wiztower.handlers.WizardTowerPlugin$WizardMizgogDialogue'
QUEST = 'content.region.misthalin.wiztower.quest.ImpCatcher'
NPC = 706
INDEX = 21            # ImpCatcher's index
BLACK, RED, WHITE, YELLOW, AMULET = 1474, 1470, 1476, 1472, 1478
BEADS = [BLACK, RED, WHITE, YELLOW]
TABLE = [3102, 3163, 2]

NEEDED_EVENTS = ['add', 'removeFire', 'containsItem', 'groundCreate', 'openComponent', 'jingle', 'lock', 'submitPulse',
                 'getObject', 'sceneryReplace', 'unlock', 'animate', 'faceLocation']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
PULSE = {'op': 'pulse', 'i': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, beads=(), **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', BEADS + [AMULET])
    if beads:
        out['inventory'] = {str(b): 1 for b in beads}
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started: "Give me a quest!", the three demands.
    yield case('not started: give me a quest', start, 1)
    yield case('not started: what?', start + C(1), 2)
    menu = start + C(2)
    yield case('not started: the demands', menu, len(menu) - 1)
    please = menu + [O(1)]
    yield case('please', please, len(please) - 1)
    story = please + C(5)
    yield case('please: the story', story, None)
    yield case('please: the beads', please + C(4), len(please) + 3)
    offer = story + C(1)
    yield case('please: the offer', offer, len(offer) - 1)
    yield case("please: I'll try", offer + [O(1)], len(offer))
    yield case("please: that's great", offer + [O(1), H()], len(offer) + 1)
    yield case('please: the start', offer + [O(1), H(), H()], len(offer) + 2)
    yield case('please: after the start', offer + [O(1), H(), H(), H()], None)
    yield case('please: better things to do', offer + [O(2)], len(offer))
    yield case('please: better things, the end', offer + [O(2), H()], len(offer) + 1)
    yield case('please: an unknown option', offer + [H(9)], len(offer))
    yield case('or else', menu + [O(2)] + C(2), len(menu) + 1)
    yield case('or else: the end', menu + [O(2)] + C(3), len(menu) + 3)
    yield case('stop messing around', menu + [O(3)] + C(1), len(menu) + 1)
    yield case('stop messing around: the end', menu + [O(3)] + C(2), len(menu) + 2)
    yield case('an unknown demand', menu + [H(9)], len(menu))
    yield case('not started: unregistered', start, 1, registered=False)
    # Stage 10: the beads.
    yield case('stage 10: the question', start, 1, stage=10)
    yield case('stage 10: none yet', start + C(2), 2, stage=10)
    yield case('stage 10: none yet, the end', start + C(3), 3, stage=10)
    for held in ([BLACK], [RED], [WHITE], [YELLOW], [BLACK, RED, WHITE]):
        yield case(f'stage 10: some ({held})', start + C(2), 2, stage=10, beads=held)
    yield case('stage 10: some, the end', start + C(3), 3, stage=10, beads=[RED])
    all4 = start + C(1)
    yield case('stage 10: all four', all4, len(all4) - 1, stage=10, beads=BEADS)
    yield case('stage 10: give them here', all4 + C(1), len(all4), stage=10, beads=BEADS)
    yield case('stage 10: you give the beads', all4 + C(2), len(all4) + 1, stage=10, beads=BEADS)
    hand = all4 + C(3)
    yield case('stage 10: the hand-in', hand, len(hand) - 1, stage=10, beads=BEADS)
    table = [16171] + TABLE
    yield case('stage 10: the finish, the table replaced', hand + [PULSE], len(hand), stage=10, beads=BEADS,
               objects=[table], questRandom=[0])
    yield case('stage 10: the finish, the table kept', hand + [PULSE], len(hand), stage=10, beads=BEADS,
               objects=[[16170] + TABLE], questRandom=[0])
    yield case('stage 10: the finish, the amulet dropped', hand + [PULSE], len(hand), stage=10, beads=BEADS,
               objects=[table], questRandom=[0], room=0)
    yield case('stage 10: the finish, no table', hand + [PULSE], len(hand), stage=10, beads=BEADS, questRandom=[0])
    yield case('stage 10: the finish, then the reward closed', hand + [PULSE, {'op': 'close'}], None, stage=10,
               beads=BEADS, objects=[table], questRandom=[0])
    # Complete: the two questions.
    yield case('complete: options', start, 1, stage=100)
    yield case('complete: more quests', start + [O(1)] + C(1), 2, stage=100)
    yield case('complete: more quests, the end', start + [O(1)] + C(2), None, stage=100)
    yield case('complete: spells', start + [O(2)] + C(1), 2, stage=100)
    yield case('complete: spells, the end', start + [O(2)] + C(2), None, stage=100)
    yield case('complete: an unknown option', start + [H(9)], 1, stage=100)
    # A stage without a branch: nothing opens, Continue does nothing.
    yield case('stage 50: nothing', start, 1, stage=50)
    yield case('stage 50: Continue', start + [H()], None, stage=50)
    yield case('close mid-way', start + C(2) + [{'op': 'close'}], 2, stage=10)
