"""Cases for rune-mysteries: what the original DukeHoracioDialogue and its Rune Mysteries file do, recorded by
oracle/rune-mysteries/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, ...) plus the quest
kit's `questClasses` (RuneMysteries, registered through ClassScanner's QUEST branch), `questDefinitions` (Dragon
Slayer and The Lost Tribe by their constructor values) and `questStages`. Actions: `register` (the Duke's
dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button). Dragon Slayer's file (the anti-dragon
shield, docs/dragon-slayer.md) is talked through; The Lost Tribe's is that quest's content: a case offers and loads
it but never talks inside it.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.DukeHoracioDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.runemysteries.RuneMysteries'
NPC = 741
INDEX = 27            # RuneMysteries' index
DRAGON_SLAYER = 18
LOST_TRIBE = 84
TALISMAN, SHIELD = 1438, 1540
# The Lost Tribe's class (its file's cases register it, so its setStage and getConfig run unchanged).
TRIBE = 'content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe'
BROOCH, SILVERWARE, TREATY = 5008, 5011, 5012

NEEDED_EVENTS = ['setVarp', 'add', 'groundCreate', 'containsItem', 'location', 'newNpc']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def case(name, actions, sweep=None, stage=0, ds=0, tlt=0, tribe=False, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [TALISMAN, SHIELD] + ([BROOCH, SILVERWARE, TREATY] if tribe else []))
    out['questClasses'] = [QUEST, TRIBE] if tribe else [QUEST]
    out['questDefinitions'] = [['DRAGON_SLAYER', DRAGON_SLAYER, 17, 2, 176, 0, 1, 10]] + (
        [] if tribe else [['THE_LOST_TRIBE', LOST_TRIBE, 83, 1, 465, 0, 0, 0]])
    out['questStages'] = {str(INDEX): stage, str(DRAGON_SLAYER): ds, str(LOST_TRIBE): tlt}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('greeting', start, 1)
    menu = start + [H(1)]
    yield case('options', menu, 2)
    yield case('where can I find money', menu + [O(2), H(1)], 3)
    ask = menu + [O(1), H(1)]                       # "Have any quests for me?", then "Let me see..." and the file
    yield case('quests: let me see', ask, 4)
    # Not started: the file's offer, accepted (the talisman and the start) or declined.
    offer = ask + [H(1), H(1), H(1), H(1)]          # three NPC pages, then the options
    yield case('not started: the offer', offer, 8)
    sure = offer + [O(1), H(1)]                     # "Sure, no problem.", the thanks
    yield case('not started: sure', sure, 10)
    yield case('not started: the talisman and the start', sure + [H(1)], len(sure))
    yield case('not started: started then continue', sure + [H(1), H(1)], len(sure) + 1)
    yield case('not started: full inventory, the talisman dropped', sure + [H(1)], len(sure), room=0)
    yield case('not started: full inventory, no location', sure + [H(1)], len(sure), room=0, noLocation=True)
    yield case('not started: not right now', offer + [O(2), H(1), H(1)], len(offer) + 1)
    yield case('not started: started, talk again', sure + [H(1), H(1), TALK, H(1), O(1), H(1), H(1), H(1)], None)
    # Started: the reminder; past the talisman: nothing to do; between 1 and 9 the file abandons itself.
    yield case('stage 10: the reminder', ask + [H(1), H(1), H(1)], 5, stage=10)
    yield case('stage 30: under control', ask + [H(1), H(1)], 5, stage=30)
    yield case('stage 99: under control', ask + [H(1), H(1)], None, stage=99)
    yield case('stage 5: the file abandoned', ask + [H(1), H(1)], 5, stage=5)
    # Complete: no file, the castle line.
    yield case('complete: under control', ask + [H(1), H(1)], 4, stage=100)
    # Dragon Slayer under way, or done without the shield: its file offered (one option loads it at once).
    yield case('dragon slayer started: its file loaded', start, 1, ds=5)
    yield case('dragon slayer done, no shield', start, 1, ds=100)
    yield case('dragon slayer done, shield held', start + [H(1)], 1, ds=100, inventory={str(SHIELD): 1})
    yield case('dragon slayer done, shield banked', start, 1, ds=100, bankItems={str(SHIELD): 1})
    # The Lost Tribe under way: its file (and its NPC field) offered; complete: not offered.
    yield case('lost tribe started: its file loaded', start, 1, tlt=10)
    yield case('lost tribe complete', start + [H(1)], 1, tlt=100)
    # Both: the choice, each loading its file under the greeting.
    yield case('both: the choice', start, 1, ds=5, tlt=10)
    yield case('both: dragon slayer chosen', start + [O(1)], 2, ds=5, tlt=10)
    yield case('both: lost tribe chosen', start + [O(2)], 2, ds=5, tlt=10)
    # Dragon Slayer's file talked through: the story and the shield (20 to 99 without it), the warning (20 with it),
    # the shield again after the quest, the file abandoned otherwise.
    story = start + [H(1)] * 13
    yield case('dragon slayer 20: the story', start + [H(1)] * 12, None, ds=20)
    yield case('dragon slayer 20: the shield', story, len(story) - 1, ds=20, room=1)
    yield case('dragon slayer 20: the shield dropped', story, len(story) - 1, ds=20, room=0)
    yield case('dragon slayer 20: the shield: the end', story + [H(1)], None, ds=20, room=1)
    yield case('dragon slayer 50: the shield', story + [H(1)], None, ds=50, room=1)
    yield case('dragon slayer 20: shield held: the warning', start + [H(1), H(1), H(1)], 2, ds=20,
               inventory={str(SHIELD): 1})
    yield case('dragon slayer 20: shield worn: the warning', start + [H(1), H(1)], None, ds=20,
               equipment={str(SHIELD): 1})
    yield case('dragon slayer 50: shield banked: abandoned', start + [H(1), H(1)], 1, ds=50,
               bankItems={str(SHIELD): 1})
    yield case('dragon slayer 10: abandoned', start + [H(1), H(1)], 1, ds=10)
    again = start + [H(1)] * 5
    yield case('dragon slayer done: the shield again', again, len(again) - 1, ds=100, room=1)
    yield case('dragon slayer done: the shield again: the end', again + [H(1)], None, ds=100, room=1)
    # The Lost Tribe's file talked through (the class registered): each stage band to its end and a Continue past it,
    # the items each band reads held or not, the treaty added or dropped, the female form of Sigmund's line.
    def tribe_walk(name, tlt, depth, sweep_at=None, **world):
        for n in range(depth + 2):
            sweep = 1 + n if n == sweep_at else None
            yield case(f'lost tribe {name}: {n} continues', start + [H(1)] * n, sweep, tlt=tlt, tribe=True, **world)
    yield from tribe_walk('20', 20, 8, 8)
    yield from tribe_walk('20, female', 20, 8, 7, male=False)
    yield from tribe_walk('30 with the brooch', 30, 11, 11, inventory={str(BROOCH): 1})
    yield from tribe_walk('30 without the brooch', 30, 1, 1)
    yield from tribe_walk('40', 40, 1, 1, inventory={str(BROOCH): 1})
    yield from tribe_walk('44', 44, 4, 4)
    yield from tribe_walk('46', 46, 5, 5)
    yield from tribe_walk('49 with the silverware', 49, 9, 9, inventory={str(SILVERWARE): 1})
    yield from tribe_walk('49 with the silverware, full', 49, 9, 9, inventory={str(SILVERWARE): 1}, room=0)
    yield from tribe_walk('49 without the silverware', 49, 1, 1)
    yield from tribe_walk('45', 45, 1, None)
    yield case('lost tribe 20 with dragon slayer: chosen and talked', start + [O(2)] + [H(1)] * 3, 3, ds=5, tlt=20,
               tribe=True)
