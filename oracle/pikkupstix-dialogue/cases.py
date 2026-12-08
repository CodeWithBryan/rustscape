"""Cases for pikkupstix-dialogue: what the original PikkupstixDialogue does, recorded by
oracle/pikkupstix-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, room, freeSlots, shop,
levels (static) and skills (dynamic), mastered, varps, attrs) plus the quest kit's `questClasses` (WolfWhistle,
registered through ClassScanner's QUEST branch), `questStages` and `questRandom` (the finish's jingle draw).
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.asgarnia.taverley.dialogue.PikkupstixDialogue'
QUEST = 'content.region.asgarnia.taverley.quest.WolfWhistle'
NPC = 6971
INDEX = 146           # WolfWhistle's index
SUMMONING = 23
BONES, POUCH, HOWL, KEY = 2859, 12047, 12425, 12528
CHARM, EMPTY, SHARDS = 12158, 12155, 12183
CAPE, TRIMMED, HOOD, COINS = 12169, 12170, 12171, 995

NEEDED_EVENTS = ['setVarp', 'setVarbit', 'add', 'remove', 'containsItem', 'contains', 'groundCreatePlayer',
                 'openComponent', 'openInfoBars', 'jingle', 'addExperience', 'staticLevel', 'skillLevel',
                 'masteredSkills', 'openShop', 'freeSlots', 'username', 'ContentAPI.getVarp', 'setAttribute']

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


def case(name, actions, sweep=None, stage=0, static=1, dynamic=1, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('varps', {})
    out.setdefault('stackable', [CHARM, EMPTY, SHARDS, COINS])
    out.setdefault('unstackable', [BONES, POUCH, KEY, CAPE, TRIMMED, HOOD])
    out['stackable'] = out['stackable'] + [HOWL]
    out['levels'] = {str(SUMMONING): static}
    out['skills'] = {str(SUMMONING): dynamic}
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def inv(**items):
    names = dict(bones=BONES, pouch=POUCH, howl=HOWL, key=KEY, charm=CHARM, empty=EMPTY, shards=SHARDS, coins=COINS)
    return {str(names[k]): v for k, v in items.items()}


def cases():
    start = [REGISTER, TALK]
    # Stage 0: the introduction, then end() and quest.start(player) (stage 10).
    yield case('not started: greeting', start, 1)
    intro = start + C(33)
    yield case('not started: the story', intro, None)
    yield case('not started: the start', intro + [H(1)], len(intro))
    # Stage 10: the reminder.
    yield case('stage 10: the reminder', start + C(4), 1, stage=10)
    # Stage 20: the teeth, the wolpertinger and stage 30.
    yield case('stage 20: the wolpertinger', start + C(19), 1, stage=20)
    yield case('stage 20: stage 30', start + C(20), 21, stage=20)
    # Stage 30: without the bones the reminder ends; with them the items, stage 40 and the obelisk explained.
    yield case('stage 30: no bones', start + [H(1)], 1, stage=30)
    yield case('stage 30: one bone only', start + [H(1)], 1, stage=30, inventory=inv(bones=1))
    given = start + C(2)
    yield case('stage 30: the items given', given, len(given) - 1, stage=30, inventory=inv(bones=2))
    yield case('stage 30: the items dropped', given, len(given) - 1, stage=30, inventory=inv(bones=2), room=1)
    yield case('stage 30: the obelisk explained', given + C(12), None, stage=30, inventory=inv(bones=2))
    # Stage 40: the pouch and scroll handed over (stage 50), or the key given when it is nowhere.
    yield case('stage 40: no key anywhere', start + [H(1)], 1, stage=40)
    yield case('stage 40: no key, dropped', start, 1, stage=40, room=0)
    yield case('stage 40: key held', start, 1, stage=40, inventory=inv(key=1))
    yield case('stage 40: key banked', start, 1, stage=40, bankItems=inv(key=1))
    yield case('stage 40: trapdoor unlocked', start, 1, stage=40, attrs={'has-key': True})
    yield case('stage 40: only the pouch', start, 1, stage=40, inventory=inv(pouch=1, key=1))
    yield case('stage 40: only the scroll', start, 1, stage=40, inventory=inv(howl=5))
    both = inv(pouch=1, howl=10)
    yield case('stage 40: the pouch and scroll', start + C(12), 1, stage=40, inventory=both)
    yield case('stage 40: stage 50', start + C(13), 14, stage=40, inventory=both)
    # Stage 50: hurry up; the supplies again when the pouch or the scroll is missing.
    yield case('stage 50: hurry up', start + [H(1)], 1, stage=50, inventory=both)
    yield case('stage 50: the supplies again', start, 1, stage=50)
    yield case('stage 50: the supplies, the pouch held', start, 1, stage=50, inventory=inv(pouch=1, charm=2))
    yield case('stage 50: the supplies banked', start, 1, stage=50, bankItems=inv(charm=2, empty=2, key=1))
    yield case('stage 50: the supplies taken before', start, 1, stage=50,
               attrs={'taken-summoning-supplies': True})
    yield case('stage 50: the trapdoor open', start, 1, stage=50, varps={'1178': 4096})
    yield case('stage 50: the trapdoor closed', start, 1, stage=50, varps={'1178': 2048})
    yield case('stage 50: the supplies dropped', start, 1, stage=50, room=1)
    # Stage 60: drained (so, how did it go?) or refreshed (the finish).
    yield case('stage 60: drained', start + C(11), 1, stage=60, static=2, dynamic=0)
    refreshed = start + C(12)
    yield case('stage 60: refreshed', refreshed, 1, stage=60, static=2, dynamic=2)
    yield case('stage 60: over-refreshed', refreshed, None, stage=60, static=2, dynamic=3)
    yield case('stage 60: the finish', refreshed + [H(1)], len(refreshed), stage=60, static=1, dynamic=1,
               questRandom=[2])
    yield case('stage 60: the finish, the charms dropped', refreshed + [H(1)], len(refreshed), stage=60,
               questRandom=[0], room=0, varps={'1178': 4101})
    # Stage 100: the options and topics, the shop, the skillcapes.
    yield case('complete: greeting', start + [H(1)], 1, stage=100)
    menu = start + [H(1)]
    yield case('complete: about summoning', menu + [O(1)] + [H(1), H(1)], None, stage=100)
    for topic in (1, 2, 3, 4):
        about = menu + [O(1), H(1), H(1), O(topic)]
        yield case(f'complete: topic {topic}', about + [H(1)], len(about) - 1, stage=100)
    general = menu + [O(1), H(1), H(1), O(1)] + C(6)
    for topic in (1, 2, 3):
        yield case(f'complete: overview topic {topic}', general + [O(topic), H(1)], len(general), stage=100)
    yield case('complete: the shop', menu + [O(2), H(1), H(1)], len(menu) + 2, stage=100)
    yield case('complete: the shop refused', menu + [O(2), H(1), H(1)], None, stage=100, shop=False)
    yield case('complete: skillcapes', menu + [O(3), H(1), H(1), O(3)], len(menu) + 2, stage=100)
    # A master: the cape for 99000 coins.
    master = start + [H(1)]
    yield case('master: greeting', master, 1, stage=100, static=99)
    yield case('master: other options', master + [O(2)], None, stage=100, static=99)
    yield case('master: shop', master + [O(3), H(1), H(1)], None, stage=100, static=99)
    yield case('master: skillcapes', master + [O(4), H(1), H(1)], None, stage=100, static=99)
    buy = master + [O(1), H(1), H(1)]
    yield case('master: declined', buy + [O(1), H(1), H(1)], None, stage=100, static=99)
    yield case('master: bought', buy + [O(2), H(1), H(1)], len(buy) + 1, stage=100, static=99,
               inventory=inv(coins=99000))
    yield case('master: bought, trimmed', buy + [O(2), H(1)], len(buy) + 1, stage=100, static=99, mastered=2,
               inventory=inv(coins=100000))
    yield case('master: no room', buy + [O(2), H(1), H(1)], len(buy) + 1, stage=100, static=99, freeSlots=1,
               inventory=inv(coins=99000))
    yield case('master: no coins', buy + [O(2), H(1)], len(buy) + 1, stage=100, static=99, inventory=inv(coins=5))
    yield case('master: the cape does not fit', buy + [O(2), H(1)], len(buy) + 1, stage=100, static=99, room=1,
               inventory=inv(coins=99000))
    yield case('close mid-way', start + [{'op': 'close'}], 2, stage=20)
