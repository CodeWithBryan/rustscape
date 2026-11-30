"""Cases for man-dialogue-plugin: what the original does, recorded by oracle/man-dialogue-plugin/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`,
`draws`: the answers of RandomFunction.RANDOM.nextInt in order, 0 once used up) and its `actions`. Actions:
`register` (class: the scanned name), `openId` (key, npc: an index into npcs), `handle` (c: interface, b: button,
the Continue packet), `close`, `input` (v), `closeEvent` and the other dialogue-dsl actions. `sweep` is the index
of an action whose recorded calls each fail once in turn, or None.

Talk-to passes only the NPC, so `open`'s cider branch (an Item second argument) is never reached: no case passes
an Item, as no caller of the pinned source does.
"""

CLASS = 'content.global.dialogue.ManDialoguePlugin'
# ManDialoguePlugin.NPC_IDS: every id is registered; the Lumbridge men and women are 1-6.
IDS = [1, 2, 3, 4, 5, 6, 16, 24, 25, 170, 1086, 2675, 2776, 3224, 3225, 3227, 5923, 5924]
NPC = 1

# Recorded call names the corpus must reach (the generator fails without them): open's one draw and the end's
# chatbox close.
NEEDED_EVENTS = ['RANDOM.nextInt', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
CLOSE = {'op': 'close'}


def talk(key=NPC):
    return {'op': 'openId', 'key': key, 'npc': 0}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b)."""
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
    start = [REGISTER, talk()]
    # The greeting and its one draw, then each stage the draw selects, line by line to the end and one Continue past
    # it. RANDOM.nextInt(5) answers 0 to 4; a draw of 1 becomes stage 0.
    # Draws 0 and 1: "I'm very well thank you.", the end.
    for d in (0, 1):
        yield case(f'draw {d} greeting', start, 1, draws=[d])
        yield case(f'draw {d} answer', start + [H()], 2, draws=[d])
        yield case(f'draw {d} end', start + [H(), H()], 3, draws=[d])
        yield case(f'draw {d} after the end', start + [H(), H(), H()], None, draws=[d])
    # Draw 2: "Who are you?", the bold adventurer, the noble profession, the end.
    for n in range(1, 5):
        yield case(f'draw 2 step {n}', start + [H()] * n, 1 + n, draws=[2])
    yield case('draw 2 after the end', start + [H()] * 5, None, draws=[2])
    # Draw 3: "I'm fine, how are you?", "Very well thank you.", the end.
    for n in range(1, 4):
        yield case(f'draw 3 step {n}', start + [H()] * n, 1 + n, draws=[3])
    yield case('draw 3 after the end', start + [H()] * 4, None, draws=[3])
    # Draw 4: "No, I don't want to buy anything!", the end.
    yield case('draw 4 greeting', start, 1, draws=[4])
    yield case('draw 4 answer', start + [H()], 2, draws=[4])
    yield case('draw 4 end', start + [H(), H()], 3, draws=[4])
    # Stage 5 (the new king) needs a draw of 5, which RANDOM.nextInt(5) never answers; the stand-in answers what the
    # case says, so the stage's body is covered too.
    yield case('draw 5 king', start + [H()], 2, draws=[5])
    yield case('draw 5 end', start + [H(), H()], 3, draws=[5])
    # No draws listed: the stand-in answers 0.
    yield case('no draws', start + [H(), H()], None)
    # Two conversations in a row draw twice.
    yield case('talk twice', start + [H(), H(), talk(), H()], 4, draws=[0, 2])
    # The button and interface are not read.
    yield case('other button', start + [H(7, 228), H(3)], None, draws=[2])
    # Every registered id opens the plugin; one not in NPC_IDS does not.
    for key in IDS[1:]:
        yield case(f'key {key}', [REGISTER, talk(key)], None, draws=[3], npcs=[key])
    yield case('key 7 not registered', [REGISTER, talk(7)], 1, npcs=[7])
    # Lifecycle around the plugin.
    yield case('not registered', [talk()], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H()], 1)
    yield case('closed then continue', start + [CLOSE, H()], None, draws=[2])
    yield case('registered only', [REGISTER], 0)
