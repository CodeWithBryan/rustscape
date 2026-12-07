"""Cases for sedridor-dialogue: what the original WizardTowerPlugin.SedridorDialogue does, recorded by
oracle/sedridor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, room, ...) plus the
quest kit's `questClasses` (RuneMysteries, registered through ClassScanner's QUEST branch) and `questStages`.
Actions: `register` (Sedridor's dialogue, the nested class), `openId` (Talk-to), `handle` (Continue; an option is
its button). The retrieval pulse Sedridor submits for a lost package is recorded (`submitPulse`), never run: the
dialogue's stage 807 is reached only from that pulse.
"""

CLASS = 'content.region.misthalin.wiztower.handlers.WizardTowerPlugin$SedridorDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.runemysteries.RuneMysteries'
NPC = 300
INDEX = 27            # RuneMysteries' index
TALISMAN, PACKAGE, NOTES = 1438, 290, 291

NEEDED_EVENTS = ['setVarp', 'add', 'remove', 'containsItem', 'groundCreate', 'location', 'openComponent', 'jingle',
                 'essenceTeleport', 'finishTask', 'graphics', 'lock', 'submitPulse', 'username']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [TALISMAN, PACKAGE, NOTES])
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('greeting', start, 1)
    # Not started (and any stage without a branch): two options.
    menu = start + [H(1)]
    yield case('not started: options', menu, 2)
    yield case('not started: looking around', menu + [O(1)] + C(2), 3)
    down = menu + [O(2)] + C(10)
    yield case('not started: what are you doing down here', down, 4)
    yield case('stage 40: the default options', menu + [O(1)], 2, stage=40)
    yield case('stage 99: the default options', menu, 2, stage=99)
    # Stage 10: the head wizard, the talisman handed over (stage 20) and the package (stage 30).
    s10 = menu
    yield case('stage 10: three options', s10, 2, stage=10, inventory={str(TALISMAN): 1})
    yield case('stage 10: looking around', s10 + [O(1)] + C(2), None, stage=10)
    yield case('stage 10: down here', s10 + [O(2)] + C(9), None, stage=10)
    wizard = s10 + [O(3)] + C(4)                    # "I'm looking for the head wizard." .. the hand-over options
    yield case('stage 10: hand it over?', wizard, len(wizard) - 1, stage=10, inventory={str(TALISMAN): 1})
    yield case('stage 10: only to the head wizard', wizard + [O(2)] + C(2) + [O(1)], len(wizard) + 1, stage=10,
               inventory={str(TALISMAN): 1})
    yield case("stage 10: don't have it", wizard + [O(1)] + C(2), len(wizard) + 1, stage=10)
    hand = wizard + [O(1), H(1)]                    # "Ok, here you are.", the talisman handed (stage 51 next)
    yield case('stage 10: the talisman handed', hand + [H(1)], len(hand), stage=10, inventory={str(TALISMAN): 1})
    story = hand + C(9)                             # stages 51 .. 59: the options
    yield case('stage 10: the story', story, len(story) - 1, stage=10, inventory={str(TALISMAN): 1})
    yield case("stage 10: no, I'm busy", story + [O(2)] + C(2), len(story), stage=10, inventory={str(TALISMAN): 1})
    deliver = story + [O(1)] + C(5)                 # "Yes, certainly." .. stage 74: the package and stage 30
    yield case('stage 10: the package given', deliver, len(deliver) - 1, stage=10, inventory={str(TALISMAN): 1})
    yield case('stage 10: the package and the end', deliver + [H(1)], None, stage=10,
               inventory={str(TALISMAN): 1})
    yield case('stage 10: the package dropped', deliver, len(deliver) - 1, stage=10, inventory={str(TALISMAN): 1},
               room=0)
    # Stage 20 (the talisman given, the package not): straight to the story.
    yield case('stage 20: the story', start + C(9), 2, stage=20)
    yield case('stage 20: the package', start + C(9) + [O(1)] + C(5), None, stage=20)
    # Stage 30: the reminder; the lost package retrieved by a pulse.
    s30 = start + C(3)
    yield case('stage 30: the reminder (package held)', s30 + C(2), 4, stage=30, inventory={str(PACKAGE): 1})
    yield case('stage 30: the package banked', s30 + C(2), 4, stage=30, bankItems={str(PACKAGE): 1})
    lost = s30 + C(3)
    yield case('stage 30: the package lost and retrieved', lost, len(lost) - 1, stage=30)
    # Stage 50: the notes, the secret, the talisman returned and the quest finished.
    s50 = start + C(4)
    yield case('stage 50: the notes lost', s50 + C(2), 4, stage=50)
    secret = s50 + C(24)                            # stages 905 .. 928
    notes = {str(NOTES): 1}
    yield case('stage 50: the secret', secret, None, stage=50, inventory=notes)
    yield case('stage 50: the finish', secret + [H(1)], len(secret), stage=50, inventory=notes, questRandom=[0])
    yield case('stage 50: the finish, the talisman dropped', secret + [H(1)], len(secret), stage=50, inventory=notes,
               questRandom=[0], room=0)
    # After the quest: the essence teleport (and the diary task) or looking around.
    after = start + C(3)
    yield case('complete: options', after, 4, stage=100)
    yield case('complete: looking around', after + [O(1)] + C(2), len(after), stage=100)
    yield case('complete: the essence teleport', after + [O(2), H(1)], len(after) + 1, stage=100)
    yield case('close mid-way', start + [{'op': 'close'}], 2, stage=30)
