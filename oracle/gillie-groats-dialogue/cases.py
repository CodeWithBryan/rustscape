"""Cases for gillie-groats-dialogue: what the original does, recorded by oracle/gillie-groats-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: DialogueInterpreter.open(id, args...), CowMilkingPlugin's open(3807, true, true)), `handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.cooksassistant.GillieGroatsDialogue'
NPC = 3807

# Recorded call names the corpus must reach (the generator fails without them): the end's chatbox close.
NEEDED_EVENTS = ['closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


def MILK(*args):
    """DialogueInterpreter.open(3807, args...): CowMilkingPlugin passes (true, true) for a dairy cow milked without a
    bucket or a pail."""
    return {'op': 'openArgs', 'key': NPC, 'args': list(args)}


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
    # Talk-to (one argument, the NPC): the HAPPY greeting (open), then the three options.
    yield case('greeting', start, 1)
    yield case('options', menu, 2)
    # "Who are you?" (10 to 12) and the end at 1000.
    who = menu + [H(2)]
    yield case('who are you', who, 3)
    yield case('who are you buckets', who + [H(1)], 4)
    yield case('who are you sell to market', who + [H(1), H(1)], 5)
    yield case('who are you end', who + [H(1)] * 4, 7)
    yield case('who are you after the end', who + [H(1)] * 5, 8)
    # "Can you tell me how to milk a cow?" (20 to 25) and the end.
    milk = menu + [H(3)]
    yield case('how to milk', milk, 3)
    yield case('how to milk bucket', milk + [H(1)], 4)
    yield case('how to milk dairy cow', milk + [H(1)] * 4, 7)
    yield case('how to milk last line', milk + [H(1)] * 6, 9)
    yield case('how to milk end', milk + [H(1)] * 7, 10)
    yield case('how to milk after the end', milk + [H(1)] * 8, 11)
    # "I'm fine, thanks." and the end.
    yield case("i'm fine", menu + [H(4)], 3)
    yield case("i'm fine end", menu + [H(4), H(1)], 4)
    # Buttons the options do not have (the stage stays), then a valid one.
    yield case('button out of range', menu + [H(9), H(4)], 3)
    yield case('button one', menu + [H(1), H(2)], 3)
    # Lifecycle around the plugin: without arguments she greets as her first id.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
    # The milking lesson (after the Talk-to cases, which keep their rows): CowMilkingPlugin's open(3807, true, true)
    # takes it on exactly two arguments (stage 100), five exchanges (101 to 104) to the end at 1000, and a Continue
    # after it.
    lesson = [REGISTER, MILK(True, True)]
    yield case('milk lesson', lesson, 1)
    yield case('milk lesson no milk', lesson + [H(1)], 2)
    yield case('milk lesson spilling', lesson + [H(1)] * 2, 3)
    yield case('milk lesson should have guessed', lesson + [H(1)] * 3, 4)
    yield case('milk lesson from the city', lesson + [H(1)] * 4, 5)
    yield case("milk lesson i'll do that", lesson + [H(1)] * 5, 6)
    yield case('milk lesson end', lesson + [H(1)] * 6, 7)
    yield case('milk lesson after the end', lesson + [H(1)] * 7, 8)
    # Two arguments of any value take the lesson; any other count greets.
    yield case('milk two false', [REGISTER, MILK(False, False), H(1)], 1)
    yield case('milk one argument', [REGISTER, MILK(True), H(1)], 1)
    yield case('milk three arguments', [REGISTER, MILK(True, True, True), H(1)], 1)
    yield case('milk no arguments', [REGISTER, MILK(), H(1)], 1)
    # The milking open, unregistered: false.
    yield case('milk not registered', [MILK(True, True)], 0)
