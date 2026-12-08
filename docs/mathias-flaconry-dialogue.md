# `MathiasFlaconryDialogue`

The original `MathiasFlaconryDialogue` (`content/region/kandarin/pisc/dialogue/MathiasFlaconryDialogue.java`),
ported to `world::content::pisc::mathias_flaconry_dialogue` and checked against its own JVM corpus
(`oracle/mathias-flaconry-dialogue`, `fixtures/mathias-flaconry-dialogue`). Laid out by
`tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md. Falconry itself (the activity, the
catch, the falcon's retrieve) is docs/hunter.md.

## What is ported

`MathiasFlaconryDialogue`, the DialoguePlugin of Matthias (NPC 5093), the falconer at Piscatoris: `open`
(`npc = (NPC) args[0]`; the glove 10023 worn: "Would you like a new one?" (900); the falcon 10024 worn or carried:
"Hello again." (1000); two arguments, FalconryPlugin's quick-falconry `open(5093, null, true)`: the price (90);
otherwise "Hello there." (500)) and every stage of `handle`: the greeting and the three first options, the quests
lines, what the place is and its four options (falconry's five pages loop back to them), the Hunter level 43 check
(`getLevel`), the price and the hire at stage 95 (a falcon in the bank, equipment or inventory; anything in the hands,
shield or weapon slot; 500 coins removed and the falcon put on the equipment with `add(item, true, false)`; without
the coins `end()` and "You need 500 gold coins."), the new falcon at 920 (`getBank().remove(FALCON, glove)`,
`getInventory().remove(glove, FALCON)`, the falcon on the equipment) and the falcon handed back at 1020
(`getInventory().remove(FALCON)`, `getEquipment().remove(FALCON, true)`). `FALCON` is an instance field
(`new Item(10024)`, made at every construction, the registered prototype's included).

What the original does that the source does not make obvious, kept by the port:

- The hire's checks stop at the first container holding the falcon (bank, equipment, inventory) and the first worn
  slot (hands, shield, weapon); both lead to stage 99, which ends.
- The coins are removed before the falcon is added, and neither result is read: a refused equip still says the
  glove line and keeps the coins taken.
- Stage 920 ignores what the two `remove(Item...)` calls answer (each removes what it can, then `update()`).
- A quick-falconry open leaves `npc` null; every line names 5093 by id, so nothing fails on it.
- "Yes, please." is sent with a null FacialExpression.

## The corpus

`cargo xtask mathias-flaconry-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib 1.4.28)
compiles the source unchanged over the dialogue content kit with this port's overlay and reproduces
`fixtures/mathias-flaconry-dialogue`; `cargo test -p rs09-server --test all
suite::content_dialogues::pisc::mathias_flaconry_dialogue` replays it natively. 1,146 cases: 36 designed and 1,110
injected failures (every recorded call of each swept action failing once in turn, each distinct failure once); 7,971
actions, 208,753 recorded calls.

The designed cases: Talk-to; the quests; what the place is, then the quests, not my thing, falconry's pages and a go
below Hunter 43; a go below and at 43; the hire with 500 coins, 499, none, the equip refused, a falcon banked or
carried, gloves, a shield or a weapon worn; not interested; quick-falconry to the price, its hire, not interested,
and with one argument (the normal greeting); the lost falcon (glove worn) answered yes (nothing held, the falcon and
glove banked and carried, the equip refused), no, and through quick-falconry; the falcon worn or carried, keep trying
and leave it (worn, carried, through quick-falconry); not registered; opened without arguments; closed mid-way; an
unhandled button; Continue on the options. A Continue after the dialogue has ended fails on the closed plugin's null
interpreter, as in the original.

What the failures cover: 75 of the 1,110 fail Matthias's own calls out of the dialogue library (`containsItem` 25,
`get` 21, `contains` 17, `remove` 5, `addEquip` 3, `removeFire` 2, `skillLevel` 2), and 15 the `new Item` it makes;
the others fail calls of the dialogue core on its path.

## Services

- `containsItem`, `contains`, `get(slot)` and `remove(item)` on the bank, equipment and inventory: the shared
  `content::Services` `container_*` members; `getLevel(HUNTER)`: `tutors::Host::skill_level`; the message:
  `tutors::dispatch_message`.
- Its own `Host`: `equipment_add` (EquipmentContainer's `add(item, fire, fromInventory)`), `container_remove_fire`
  (`remove(item, fireListener)`) and `container_update` (`update()`); `Container.remove(Item...)`'s body (each
  `remove(item, false)`, then `update()`) is ported in the module.
- The kit has no Container with those three overloads: this port's overlay
  (`oracle/mathias-flaconry-dialogue/stand-ins/core/game/container/Container.java`) is the kit's Container with them
  added (recorded as `addEquip`, `removeFire`, `update`; `equipRefused` refuses the add). The equip logic of
  EquipmentContainer (the item's slot, requirements, unequipping what is worn) is not run by the oracle: the corpus
  establishes the dialogue's calls, not the equipment's answer. The kit's new `EquipmentContainer` stand-in holds only
  the pinned slot constants.

## In the live world

The class is marked live (its `PORT`, `live: true`): `Live::install_ported` registers it at boot, so Talk-to and
FalconryPlugin's quick-falconry (docs/hunter.md) open it. `world/live/ported/mathias_flaconry_dialogue.rs` answers
its own calls: the equip is `live::equipment::add` (EquipmentContainer.add with the item's inventory slot, its
listeners and the weapon interface), the remove and update are the canonical container's.

The live_world `hunter` scenario's `matthiasman` part logs in beside Matthias with Hunter 60 and 500 coins, talks
to him through the greeting, the first options, "Could I have a go with your bird?", the price and "Ok, that seems
reasonable.", sees the glove line and the coins gone with the falcon worn, then asks quick-falconry ("Hello
again."), chooses "I think I'll leave it for now." and sees the falcon removed. The explorer's
`crates/headless/explore/mathias-flaconry-dialogue.toml` walks Talk-to below Hunter 43, at 43 with and without the
coins, quick-falconry, and the falcon carried.

## Rules for changes

- Run `cargo xtask mathias-flaconry-dialogue-oracle --check` and `cargo test -p rs09-server --test all
  suite::content_dialogues::pisc::mathias_flaconry_dialogue`; preserve the 1,146 cases (add designed cases at the
  end of `oracle/mathias-flaconry-dialogue/cases.py`).
- Keep the quirks above: the coins removed before an unread equip, the unread removes at 920, the prototype's
  `FALCON` made at registration (`ids`, which `init` calls right after ClassScanner's construction), and the null
  `npc` of quick-falconry.
- The overlay Container must stay the kit's Container plus the three overloads: when the kit's Container changes,
  copy the change into the overlay.
