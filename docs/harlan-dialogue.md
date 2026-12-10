# `HarlanDialogue`

The original `HarlanDialogue` (`content/region/misthalin/lumbridge/dialogue/HarlanDialogue.java`), ported to
`world::content::lumbridge::harlan_dialogue` and checked against its own JVM corpus (`oracle/harlan-dialogue`,
`fixtures/harlan-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md,
the three combat tutors together are docs/combat-tutors.md.

## What is ported

`HarlanDialogue`, the DialoguePlugin of Harlan (NPC 705), the Lumbridge melee tutor: `open` (`npc = (NPC) args[0]`,
the three first options, stage 0) and every stage of `handle`: the weapon types (four pages, then "I'd like a training
sword and shield." / "Bye"), the grant at stage 16, the shield at stage 17, the skillcapes pages and, at 99 Defence,
the cape's fee and `Skillcape.purchase(player, DEFENCE)`, and Bye. `hasBoth` and `hasItem` look in the inventory, the
bank and the equipment, in that order. `SWORD` (9703) and `SHIELD` (9704) are static constants.

What the original does that the source does not make obvious, kept by the port:

- `hasBoth` counts one per container holding the sword and one per container holding the shield: two swords in two
  containers are "both" ("You already have them!").
- With the shield alone, stage 16 stays 16: every Continue repeats "You already have a shield but I can give you a
  sword." and nothing is ever given.
- A refused add calls `end()` and still writes the next stage.
- Any button on the 99 Defence menu leads to the fee: stage 23 does not read the button.
- `Skillcape.purchase` answering false says nothing more; the next Continue ends.

## The corpus

`cargo xtask harlan-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib 1.4.28) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/harlan-dialogue`; `cargo test -p rs09-server
--test all suite::content_dialogues::lumbridge::harlan_dialogue` replays it natively. 582 cases: 27 designed and 555 injected failures
(every recorded call of each swept action failing once in turn, each distinct failure once); 4,993 actions, 144,864
recorded calls.

The designed cases: Talk-to; the weapon types to the options and to their end; the grant with nothing held, its
shield, both already held (in two containers, two swords, both worn), the shield alone, the sword alone, no inventory
room, room for one, the sword held with no room; Bye after the weapons; the skillcapes below and at 99 Defence with the
purchase bought, refused and declined; Bye; not registered; registration alone; opened without arguments (`args[0]`
of `open(id)` is the key: the cast fails); closed mid-way and at the grant; an unhandled button; Continue on the
options.

What the failures cover: 63 of the 555 fail Harlan's own calls out of the dialogue library (`containsItem` 54, `add` 5,
`staticLevel` 2, `skillcapePurchase` 2); the others fail calls of the dialogue core on Harlan's path.

## Services

All are the tutors' shared `tutors::Host` (docs/combat-tutors.md): `containsItem` and `add` on a container
(`contains_item`, `add_item`), `getStaticLevel` (`static_level`), `Skillcape.purchase` (`skillcape_purchase`) and the
static items (`constant_item`). Harlan's own `Host` trait is empty.

## In the live world

The class is marked live (its `PORT`, `live: true`): `Live::install_ported` registers it at boot (ClassScanner's DIALOGUE
branch, in scan order among the listed classes), so Talk-to (NPCTalkListener's `DialogueInterpreter.open(705, npc)`)
opens it. Its outside calls are answered by `world/live/ported/tutors.rs`: the canonical inventory, bank and equipment
(an add goes through the inventory's listeners, which send the container update), and the canonical skills.
`Skillcape.purchase` is world::skillcapes' (docs/skillcapes.md): the live_world `skillcapes` scenario buys the Defence cape.

The live_world `harlan` scenario talks to Harlan over the protocol: the options (230), the weapon types (65, 244, 241,
244, 241), the second options (228), the request (64), the sword's and the shield's item messages (241) with 9703 and
9704 arriving in the inventory, the end (CloseInterface); then the same path again ends in "You already have them!"
(242) with nothing more given.

## Not covered

The corpus runs over the kit's recording stand-ins: no packet bytes, real containers, interfaces or definitions. The
live scenario checks the grant and the refusal for both held, not every branch.
