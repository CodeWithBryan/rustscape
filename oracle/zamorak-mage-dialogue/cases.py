"""Cases for zamorak-mage-dialogue: what the original ZamorakMageDialogue does, recorded by
oracle/zamorak-mage-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, freeSlots, ...) plus the quest
kit's `questClasses` (RuneMysteries, registered through ClassScanner's QUEST branch) and `questStages`, the kit's
`varps` (varp 492, the Enter the Abyss stage the dialogue reads and sets) and this port's `hasItem` (Player.hasItem
of the uncharged orb). Actions: `register`, `openId` (Talk-to), `handle` (Continue is button 1, option k is button
k + 1), `close`.
"""

CLASS = 'content.global.skill.runecrafting.abyss.ZamorakMageDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.runemysteries.RuneMysteries'
EDGEVILLE, WILDERNESS, TELEPORTER, VARROCK, VARROCK2 = 2257, 2258, 2259, 2260, 2261
INDEX = 27  # RuneMysteries' index
ORB, CHARGED, POUCH, NOTES = 5519, 5518, 5509, 5520

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['setVarp', 'ContentAPI.getVarp', 'add', 'remove', 'hasItem', 'containsItem', 'addExperience',
                 'groundCreatePlayer']

REGISTER = {'op': 'register', 'class': CLASS}
C = {'op': 'handle', 'b': 1}


def O(k):
    """Option k of an options interface."""
    return {'op': 'handle', 'b': k + 1}


def talk(npc=VARROCK):
    return [REGISTER, {'op': 'openId', 'key': npc, 'npc': 0}]


def case(name, actions, sweep=None, npc=VARROCK, varp=0, quest=100, **world):
    out = dict(name=name, actions=actions, npcs=[npc])
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): quest}
    out['varps'] = {'492': varp}
    out['unstackable'] = [ORB, CHARGED, POUCH, NOTES]
    out.update(world)
    return out, sweep


def cases():
    # Rune Mysteries not complete: every mage refuses.
    yield case('rune mysteries not complete', talk(), 1, quest=6)
    yield case('rune mysteries not complete (edgeville)', talk(EDGEVILLE), 1, npc=EDGEVILLE, quest=0)
    # The other mages (not Varrock's): Meet me in Varrock, and stage 0 moves to 1.
    for npc in (EDGEVILLE, WILDERNESS, TELEPORTER):
        for varp in (0, 1, 3, 4):
            yield case(f'{npc}: stage {varp}', talk(npc) + [C], 2, npc=npc, varp=varp)
    yield case('edgeville: stage 0, twice', talk(EDGEVILLE) + [C] + talk(EDGEVILLE)[1:] + [C], 3, npc=EDGEVILLE)
    yield case('edgeville: stage 5 (none)', talk(EDGEVILLE) + [C], 2, npc=EDGEVILLE, varp=5)
    # Varrock, stage 0: no mood.
    yield case('varrock: stage 0', talk() + [C], 2)
    yield case('varrock (2261): stage 0', talk(VARROCK2) + [C], 2, npc=VARROCK2)
    # Stage 1: the options.
    one = talk() + [C]
    yield case('stage 1: options', one, 2, varp=1)
    yield case('stage 1: buy runes', one + [O(1), C, C], 3, varp=1)
    yield case('stage 1: all hail zamorak', one + [O(3), C], 3, varp=1)
    yield case('stage 1: nothing', one + [O(4), C, C], 4, varp=1)
    where = one + [O(2)] + [C] * 9                          # stages 20..29
    yield case('stage 1: where from', where, len(where) - 1, varp=1)
    chain = where + [C] * 25                                # 200..222, then 223: stage 2 and the orb
    yield case('stage 1: the orb', chain, len(chain) - 1, varp=1)
    yield case('stage 1: the orb, no room', chain, len(chain) - 1, varp=1, freeSlots=0)
    yield case('stage 1: the orb explained', chain + [C] * 7, len(chain) + 3, varp=1)
    # Stage 2: the orb.
    two = talk() + [C]
    yield case('stage 2: lost the orb', two + [C, C], 3, varp=2)
    yield case('stage 2: lost the orb, no room', two + [C, C], 3, varp=2, freeSlots=0)
    yield case('stage 2: holds the orb', two + [C, C, C, C], 4, varp=2, hasItem=True)
    yield case('stage 2: the charged orb', two + [C, C], 3, varp=2, inventory={str(CHARGED): 1})
    yield case('stage 2: both orbs', two + [C, C], 3, varp=2, hasItem=True, inventory={str(CHARGED): 1})
    # Stage 3: the reward.
    three = talk() + [C, C, C, C, C, C]
    yield case('stage 3: the reward', three + [C, C, C], 6, varp=3)
    yield case('stage 3: the reward, no room', three, 6, varp=3, freeSlots=0)
    # Stage 4: the questions.
    four = talk()
    for k in (1, 2, 3):
        yield case(f'stage 4: question {k}', four + [O(k), C, C], 3, varp=4)
    yield case('stage 4: close mid-way', four + [O(1), {'op': 'close'}, C], None, varp=4)
