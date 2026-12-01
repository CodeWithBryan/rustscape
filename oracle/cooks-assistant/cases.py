"""Cases for cooks-assistant: what the original Cook's Assistant does, recorded by oracle/cooks-assistant/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, ...) plus the quest kit's:
`questClasses` (registered through ClassScanner's QUEST branch), `questDefinitions` (other registered quests, by
their constructor values) and `questStages` (the saved stage of each quest index). Actions: `register` (the cook's
dialogue), `openId` (Talk-to), `handle` (Continue, an option is its button), `close`.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.cooksassistant.LumbridgeCookDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.cooksassistant.CooksAssistant'
NPC = 278
INDEX = 15            # CooksAssistant's index
LOST_TRIBE = 84       # LostTribe's index (Quest(Quests.THE_LOST_TRIBE, 84, 83, 1))
MILK, FLOUR, EGG = 1927, 1933, 1944

# Recorded call names the corpus must reach: the quest's own effects through the original framework.
NEEDED_EVENTS = ['setVarp', 'openComponent', 'jingle', 'addExperience', 'removeAttribute', 'invRemove']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, stage=0, lost_tribe=0, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST]
    # LostTribe overrides getConfig (content); its varp at these stages is 465 = 0 as the base answers here.
    out['questDefinitions'] = [['THE_LOST_TRIBE', LOST_TRIBE, 83, 1, 465, 0, 0, 0]]
    out['questStages'] = {str(INDEX): stage, str(LOST_TRIBE): lost_tribe}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Before the quest: the options, each branch, and "Yes, I'll help you." starting the quest.
    yield case('before: greeting', start, 1)
    menu = start + [H(1)]
    yield case('before: options', menu, 2)
    help_ = menu + [H(2)] + [H(1)] * 3 + [H(2)]
    yield case("before: what's wrong", menu + [H(2)], 3)
    yield case('before: accept', help_, len(help_) - 1)
    yield case('before: accept and start', help_ + [H(1)], len(help_))
    yield case('before: decline', menu + [H(2)] + [H(1)] * 3 + [H(3), H(1)], 8)
    yield case('before: cake', menu + [H(3), H(1)], 4)
    yield case('before: unhappy', menu + [H(4), H(1)], 4)
    yield case('before: hat', menu + [H(5), H(1)], 4)
    where = help_ + [H(1), H(1), H(1)]
    yield case('before: where flour (pot)', where + [H(2)], len(where), inventory={'1931': 1})
    yield case('before: where milk (no bucket)', where + [H(3), H(1)], len(where) + 1)
    yield case('before: where milk (bucket)', where + [H(3), H(1)], len(where) + 1, inventory={'1925': 1})
    yield case('before: where eggs', where + [H(4)], len(where))
    # During the quest: nothing yet, some, then all handed in.
    during = start + [H(1)]
    yield case('during: nothing', during + [H(1), H(1), H(1)], 3, stage=10)
    yield case('during: milk', during, 2, stage=10, inventory={str(MILK): 1})
    yield case('during: all three', during + [H(1)] * 4, 5, stage=10,
               inventory={str(MILK): 1, str(FLOUR): 1, str(EGG): 1})
    yield case('during: some then remind', during + [H(1)] * 3, 4, stage=10, inventory={str(EGG): 1},
               attrs={'cooks_assistant:milk_submitted': True})
    # All submitted: the end of the quest and the finish (stage 204's end() then finish()).
    done = {'cooks_assistant:all_submitted': True}
    finale = start + [H(1)] * 5
    # questRandom: Quest.finish's jingle draw, which the native host answers from the case (the oracle's draw is
    # unseeded and the jingle recorded without its id).
    yield case('finish', finale, 6, stage=50, attrs=done, questRandom=[0])
    yield case('finish then talk', finale + [TALK, H(1), H(2), H(1)], None, stage=50, attrs=done, questRandom=[0])
    # After the quest: the options and The Lost Tribe's branches.
    after = start + [H(1)]
    yield case('after: options', after, 2, stage=100)
    yield case('after: range', after + [H(4)] + [H(1)] * 5, 3, stage=100)
    yield case('after: lost tribe open', start + [H(1)] * 5, 1, stage=100, lost_tribe=10)
    yield case('after: lost tribe stage 300', after, 2, stage=100, lost_tribe=10)
    yield case('close mid-way', start + [{'op': 'close'}], 2, stage=10)
    # The stage bands' edges: 1 to 9 are neither "not started" (<= 0) nor 10..99, so the cook greets as after the
    # quest; 99 is still during it.
    yield case('stage 1: the after-quest greeting', after, 2, stage=1)
    yield case('stage 9: the after-quest options', after + [H(2), H(1)], 3, stage=9)
    yield case('stage 99: during, nothing handed in', during + [H(1), H(1), H(1)], 3, stage=99)
    yield case('stage 99: all submitted', start + [H(1)] * 5, 6, stage=99, attrs=done, questRandom=[0])
