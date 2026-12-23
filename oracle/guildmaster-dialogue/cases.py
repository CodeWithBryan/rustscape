"""Cases for guildmaster-dialogue: what the original GuildmasterDialogue does, recorded by
oracle/guildmaster-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, the containers' `inventory` and `bankItems`,
`room`: the successful adds) plus the quest kit's `questClasses` (DragonSlayer, registered through ClassScanner's
QUEST branch), `questStages` and `questPoints`. Actions: `register` (the dialogue), `openId` (Talk-to), `handle`
(Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.quest.dragonslayer.GuildmasterDialogue'
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'
NPC = 198
INDEX = 18            # DragonSlayer's index
MAZE_KEY = 1542

NEEDED_EVENTS = ['definePlugin', 'setVarp', 'hook', 'groundCreatePlayer', 'add', 'containsItem']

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


def case(name, actions, sweep=None, stage=0, points=32, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out['questPoints'] = points
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Below 32 quest points: open answers true without a word; a Continue then reads the null quest.
    yield case('31 points: nothing said', start, 1, points=31)
    yield case('31 points: a Continue', start + [H(1)], None, points=31)
    yield case('the quest unregistered', start, 1, registered=False)
    # Stage 0: the greeting, the options; the description; the quest offered and started.
    yield case('stage 0: greeting', start, 1)
    menu = start + [H(1)]
    yield case('stage 0: the options', menu, 2)
    yield case('stage 0: what is this place', menu + [O(1)], 3)
    yield case('stage 0: what is this place: the end', menu + [O(1), H(1)], None)
    offer = menu + [O(2)] + C(4)
    yield case('stage 0: the quest offered', offer, None)
    started = offer + [H(1)]
    yield case('stage 0: the quest started', started, len(started) - 1)
    yield case('stage 0: the quest started: the end', started + [H(1)], None)
    yield case('stage 0: a third option button', menu + [O(3)], None)
    # Stage 10: the reminder.
    yield case('stage 10: the reminder', start + C(4), None, stage=10)
    yield case('stage 10: the reminder: the end', start + C(5), 6, stage=10)
    # Stage 15: Oziach's quest told, then setStage(20) and its two hooks.
    menu15 = start + [H(1)]
    yield case('stage 15: what is this place', menu15 + [O(1), H(1)], None, stage=15)
    told = menu15 + [O(2)] + C(16)
    yield case('stage 15: the story', told[:-1], None, stage=15)
    yield case('stage 15: stage 20 set', told, len(told) - 1, stage=15)
    # Stage 20: the topics.
    topics = start + C(4)
    yield case('stage 20: the topics', topics, len(topics) - 1, stage=20)
    route = topics + [O(1)] + C(2)
    yield case('stage 20: the route', route, None, stage=20)
    melzar = route + [O(1)] + C(2)
    yield case('stage 20: Melzar: no key', melzar + C(1), None, stage=20, room=1)
    yield case('stage 20: Melzar: the key given', melzar + C(2), len(melzar) + 1, stage=20, room=1)
    yield case('stage 20: Melzar: the key given: the end', melzar + C(3), None, stage=20, room=1)
    yield case('stage 20: Melzar: the key dropped', melzar + C(2), len(melzar) + 1, stage=20, room=0)
    yield case('stage 20: Melzar: the key held', melzar, len(melzar) - 1, stage=20, inventory={str(MAZE_KEY): 1})
    yield case('stage 20: Melzar: the key banked', melzar + [H(1)], len(melzar) - 1, stage=20,
               bankItems={str(MAZE_KEY): 1})
    yield case('stage 20: Thalzar', route + [O(2)] + C(3), None, stage=20)
    yield case('stage 20: Lozar', route + [O(3)] + C(3), None, stage=20)
    yield case('stage 20: the ship', topics + [O(2)] + C(4), None, stage=20)
    yield case('stage 20: the shield', topics + [O(3)] + C(2), None, stage=20)
    yield case('stage 20: the dragon', topics + [O(4)] + C(7), None, stage=20)
    yield case('stage 20: off I go', topics + [O(5)] + C(1), None, stage=20)
    # Stages 30 and 40: the greeting, then the end.
    for stage in (30, 40):
        yield case(f'stage {stage}', start + [H(1)], 2, stage=stage)
    # Stage 100: the description, another maze key.
    menu100 = start + [H(1)]
    yield case('stage 100: the options', menu100, 2, stage=100)
    yield case('stage 100: what is this place', menu100 + [O(1), H(1)], None, stage=100)
    again = menu100 + [O(2), H(1)]
    yield case('stage 100: another key given', again, len(again) - 1, stage=100, room=1)
    yield case('stage 100: another key given: the end', again + [H(1)], None, stage=100, room=1)
    yield case('stage 100: another key dropped', again, len(again) - 1, stage=100, room=0)
    yield case('stage 100: a key held', again + [H(1)], len(again) - 1, stage=100, inventory={str(MAZE_KEY): 1})
    yield case('stage 100: a key banked', again, None, stage=100, bankItems={str(MAZE_KEY): 1})
    # A stage no branch names: the greeting, then nothing.
    yield case('stage 50', start + C(2), 2, stage=50)
