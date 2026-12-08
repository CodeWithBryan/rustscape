# `ZamorakMageDialogue`

The original `ZamorakMageDialogue` (`content/global/skill/runecrafting/abyss/ZamorakMageDialogue.java`), ported to
`world::content::global::zamorak_mage_dialogue` and checked against its own JVM corpus
(`oracle/zamorak-mage-dialogue`, `fixtures/zamorak-mage-dialogue`). Laid out by `tools/content_scaffold.py dialogue`;
the recipe is docs/content-porting.md. The abyss teleport it unlocks is AbyssPlugin's (docs/runecrafting.md).

## Rules for changes

- Run `cargo test -p rs09-server --test all suite::content_dialogues::global::zamorak_mage_dialogue`,
  `cargo xtask zamorak-mage-dialogue-oracle --check` (JDK 11) and the live_world `abyss` scenario. Preserve the 1,184
  cases.
- Enter the Abyss is varp 492 (`getStage`/`setStage`, saved), not a `Quest`: keep it on the shared varp services. The
  Rune Mysteries gate is the quest framework's `isComplete` (`rune_mysteries::quest_value` with
  `RepositoryIsComplete`), never a stage read of the save.
- Keep the original's two stage counters: the varp selects the branch, the plugin's own stage the line. A varp
  written mid-talk switches branch on the next Continue (stage 1's 223 continues in stage 2's 224 to 230, stage 3's
  5 in stage 4's 6 to 8), as the original does.
- `varrockMage` is `npc.getId() == 2261 || npc.getId() == 2260`: two reads of the id unless the first is 2261.

## What is ported

`ZamorakMageDialogue` with `ORBS` (5519, 5518) and `varrockMage`: `open` (Rune Mysteries not complete: `end()` and
"The mage doesn't seem interested in talking to you."; the Edgeville and wilderness mages' "Meet me in Varrock" lines
at stages 0 to 4; the Varrock mage's greeting per stage, the stage 4 options) and every branch of `handle`: the other
mages move stage 0 to 1 and end; stage 1's options and the long talk ending in the scrying orb (stage 2,
`getInventory().add(orb, player)`); stage 2's lost orb (a new one), the reminder and the charged orb handed in
(stage 3, the orb removed); stage 3's reward (stage 4, the research notes 5520 and the small pouch 5509 added or
dropped, 1000 Runecrafting experience); stage 4's three questions.

## The corpus

`cargo xtask zamorak-mage-dialogue-oracle --check` compiles ZamorakMageDialogue with the original RuneMysteries,
Quests, Quest, QuestRepository and Requirement.kt over the content kit with this port's overlay
(`oracle/zamorak-mage-dialogue/stand-ins`: the quest kit's overlay copied, plus `Player.hasItem` recorded as `hasItem`
and answered from the case's `hasItem`). 1,184 cases: 37 designed and 1,147 injected failures; 10,644 actions,
400,396 recorded calls. The designed cases: Rune Mysteries not complete; each non-Varrock mage at stages 0, 1, 3 and
4 (and 5, no line), stage 0 twice; the Varrock mages at stage 0; stage 1's four options, the talk to the orb with and
without room, and its explanation; stage 2 with the orb lost (with and without room), held, charged and both; stage
3's reward with and without room; stage 4's three questions; a close mid-way.

## Services

All shared: the varps (`get_varp`, `set_varp`), the quest framework (`rune_mysteries::quest_value`), the containers
(`container_add`, `container_remove`, `container_contains_item`), `add_experience`, `player.hasItem`
(`slayer_master_dialogue::Host::player_has_item`), `GroundItemManager.create(item, player)`
(`pikkupstix_dialogue::Host::ground_create_player`), `new Item` and the static items. The port's own `Host` is empty.

## In the live world

Live (`PORT.live`, `DEFINED_BY` AbyssPlugin): Talk-to on 2257 to 2261 opens it. The live_world `abyss` scenario does
not talk to the mages: it starts from a save with varp 492 = 4 (Enter the Abyss done), where the Edgeville mage shows
as 2259 and AbyssPlugin's Teleport takes the player to the abyss. `crates/headless/explore/zamorak-mage-dialogue.toml`
explores the Edgeville mage's stage 0 talk (a target cannot set varp 492; the Varrock mage 2260 is a varp-492 morph
whose stage 0 child is -1, hidden, and 2261 from stage 1; the Edgeville mage 2257 shows as 2258 below stage 4 and as
2259, with Teleport, at 4).

## Not covered

The scrying orb's charging (EssenceTeleport, world::runecrafting's corpus) and the whole miniquest played live end to
end: no scenario walks stages 1 to 3 over the protocol.
