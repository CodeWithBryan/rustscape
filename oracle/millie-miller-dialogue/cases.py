"""Cases for millie-miller-dialogue: what the original does, recorded by oracle/millie-miller-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.cooksassistant.MillieMillerDialogue'
NPC = 3806

# Recorded call names the corpus must reach (the generator fails without them): the end's chatbox close.
NEEDED_EVENTS = ['closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}
NAMED = {'serverName': 'Gielinor'}


def H(b, c=None):
    """The Continue packet: interp.handle(c, b). Option N of an options interface is button N + 1."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    menu = start + [H(1)]
    # The HAPPY greeting (open), then the four options.
    yield case('greeting', start, 1)
    yield case('options', menu, 2)
    # "How do I mill flour?" (stages 30 to 38): SERVER_NAME in 30 and 33, the end at 1000 and past it.
    flour = menu + [H(4)]
    yield case('mill flour', flour, 3)
    yield case('mill flour first line', flour + [H(1)], 4)
    yield case('mill flour first line named', flour + [H(1)], 4, **NAMED)
    yield case('mill flour other mills', flour + [H(1)] * 4, 7)
    yield case('mill flour other mills named', flour + [H(1)] * 4, 7, **NAMED)
    yield case('mill flour great', flour + [H(1)] * 9, 12)
    yield case('mill flour end', flour + [H(1)] * 10, 13)
    yield case('mill flour after the end', flour + [H(1)] * 11, 14)
    # "Who are you?" (10 to 12) leads into the flour lesson at 30.
    who = menu + [H(2)]
    yield case('who are you', who, 3)
    yield case('who are you answer', who + [H(1)], 4)
    yield case('who are you into flour', who + [H(1)] * 3, 6)
    yield case('who are you flour first line', who + [H(1)] * 4, 7, **NAMED)
    # "What is this place?" (20 to 22): SERVER_NAME in 20, then into the flour lesson.
    place = menu + [H(3)]
    yield case('what is this place', place, 3)
    yield case('what is this place answer', place + [H(1)], 4)
    yield case('what is this place answer named', place + [H(1)], 4, **NAMED)
    yield case('what is this place into flour', place + [H(1)] * 3, 6)
    yield case('what is this place to the end', place + [H(1)] * 13, 16)
    # "I'm fine, thanks.": the end at 1000.
    yield case("i'm fine", menu + [H(5)], 3)
    yield case("i'm fine end", menu + [H(5), H(1)], 4)
    yield case("i'm fine after the end", menu + [H(5), H(1), H(1)], 5)
    # Buttons the options do not have (the stage stays), then a valid one.
    yield case('button out of range', menu + [H(9), H(5)], 3)
    yield case('button one', menu + [H(1), H(2)], 3)
    # Lifecycle around the plugin: the greeting reads no NPC argument.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
