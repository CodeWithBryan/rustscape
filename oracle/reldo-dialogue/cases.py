"""Cases for reldo-dialogue: what the original ReldoDialogue does, recorded by oracle/reldo-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, room) plus the quest kit's
`questClasses` (LostTribe), `questDefinitions` (The Knight's Sword and Shield of Arrav, base-only by their
constructor values) and `questStages`, and this overlay's diary flags (diaryCanClaim, diaryCanReplace, diaryFlag,
diaryGrant). Actions: `register`, `openId` (Talk-to), `openArgs` (the bookcase's open(id, npc, "book")), `handle`
(Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.ReldoDialogue'
TRIBE_CLASS = 'content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe'
KNIGHT = ['THE_KNIGHTS_SWORD', 22, 21, 1, 122, 0, 1, 7]
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
NPC = 2660
TRIBE, KS, SOA = 84, 22, 29
BROOCH, BOOK = 5008, 757

NEEDED_EVENTS = ['diaryCanClaim', 'diaryCanReplace', 'diaryFlagRewarded', 'diaryGrantReplacement', 'add',
                 'groundCreatePlayer']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """The option n (from 0): button n + 2 on an options interface."""
    return H(n + 2)


def case(name, actions, sweep=None, tlt=0, ks=0, soa=0, brooch=False, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [TRIBE_CLASS]
    out['questDefinitions'] = [KNIGHT, ARRAV] if registered else []
    out['questStages'] = {str(TRIBE): tlt, str(KS): ks, str(SOA): soa}
    if brooch:
        out['inventory'] = {str(BROOCH): 1}
    out.setdefault('unstackable', [BROOCH, BOOK])
    return out, sweep


def walk(name, start, depth, sweep_at=None, **world):
    for n in range(depth + 2):
        sweep = len(start) + n - 1 if n == sweep_at else None
        yield case(f'{name}: {n} continues', start + [H(1)] * n, sweep, **world)


def cases():
    talk = [REGISTER, TALK]
    # The greeting menu.
    yield case('the menu', talk, 1)
    yield case('the menu at 40 with the brooch', talk, 1, tlt=40, brooch=True)
    yield case('the menu at 40 without the brooch', talk, None, tlt=40)
    yield case('the menu at 41 with the brooch', talk, None, tlt=41, brooch=True)
    yield case('unregistered quests', talk, 1, registered=False)
    yield case('unregistered quests: hello', talk + [O(0)], None, registered=False)
    yield case('unregistered quests: hello, continue', talk + [O(0), H(1)], 2, registered=False)
    yield case('an unlisted button', talk + [O(3), H(1)], None)
    # The brooch.
    yield from walk('the brooch', talk + [O(2)], 7, 6, tlt=40, brooch=True)
    yield case('the brooch at 40: a second talk', talk + [O(2)] + [H(1)] * 7 + [TALK], None, tlt=40, brooch=True)
    # The diary.
    diary = talk + [O(1)]
    yield case('the diary: the topics', diary + [H(1)], 2)
    for n, depth in ((0, 4), (1, 3), (2, 3), (3, 2)):
        yield from walk(f'the diary: topic {n + 1}', diary + [H(1), O(n)], depth, 0 if n < 2 else None)
    yield from walk('the diary: the claim', diary + [H(1)], 14, 4, diaryCanClaim=True)
    yield case('the diary: the claim, all flags', diary + [H(1)] * 6, 5, diaryCanClaim=True, diaryFlag=True)
    yield case('the diary: the claim then a topic', diary + [H(1)] * 15 + [O(2), H(1)], None, diaryCanClaim=True)
    yield from walk('the diary: the replacement', diary + [H(1)], 3, 1, diaryCanReplace=True)
    yield case('the diary: the replacement, granted', diary + [H(1), H(1)], 2, diaryCanReplace=True, diaryGrant=True)
    yield case('the diary: an unlisted button', diary + [H(1), O(5), H(1)], None)
    # Shield of Arrav 0: the quest, trade, librarian.
    hello = talk + [O(0)]
    yield case('arrav 0: hello', hello, 2)
    yield case('arrav 0: the menu', hello + [H(1)], None)
    yield from walk('arrav 0: a quest', hello + [H(1), O(0)], 6, 4)
    yield from walk('arrav 0: trade', hello + [H(1), O(1)], 4)
    yield from walk('arrav 0: librarian', hello + [H(1), O(2)], 3)
    yield case('arrav 0: an unlisted button', hello + [H(1), O(4), H(1)], None)
    # Shield of Arrav 10: the book's whereabouts; the bookcase.
    yield from walk('arrav 10: hello', hello, 3, None, soa=10)
    book = [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 'book']}]
    yield from walk('arrav 10: the book', book, 2, 1, soa=10)
    yield case('arrav 10: the book, full', book + [H(1), H(1)], 2, soa=10, room=0)
    yield case('the book at arrav 0', book + [H(1)], None)
    yield case('a number for the book', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 5]}], None)
    yield case('null for the book', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, None]}], None)
    yield case('other text for the book', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 'x']}], None)
    yield case('three arguments', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 'book', 1]}], None)
    # Shield of Arrav 20: Baraeck.
    yield from walk('arrav 20', hello, 5, 5, soa=20)
    # Later stages: small talk.
    for soa in (30, 100):
        yield case(f'arrav {soa}: the menu', hello + [H(1)], 2, soa=soa)
        yield from walk(f'arrav {soa}: trade', hello + [H(1), O(0)], 4, None, soa=soa)
        yield from walk(f'arrav {soa}: librarian', hello + [H(1), O(1)], 3, None, soa=soa)
        yield case(f'arrav {soa}: an unlisted button', hello + [H(1), O(3), H(1)], None, soa=soa)
    # The Knight's Sword 10.
    yield case('knight 10: the menu', hello + [H(1)], 2, ks=10)
    yield from walk('knight 10: the dwarves', hello + [H(1), O(2)], 9, 9, ks=10)
    yield from walk('knight 10: trade', hello + [H(1), O(0)], 4, None, ks=10)
    yield from walk('knight 10: librarian', hello + [H(1), O(1)], 3, None, ks=10, soa=20)
    yield case('knight 20 at arrav 20', hello + [H(1)], None, ks=20, soa=20)
