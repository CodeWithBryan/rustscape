# Ported content

Every piece of original content ported through the content kit (docs/content-porting.md), with its JVM corpus and
case count. Before changing a port, read its doc's `## Rules for changes`; before changing the kit, read
[content-porting.md](content-porting.md). A new port adds its row here and its rules to its own doc, not to
AGENTS.md. [lumbridge-census.md](lumbridge-census.md) lists the Lumbridge NPCs still to port and which are ready.

| Content | Module (`crates/server/src/`) | Doc | Corpus (`cargo xtask <corpus>-oracle --check`) | Cases | Suite |
| --- | --- | --- | --- | --- | --- |
| Donie (`DonieDialogue`) | `world/content/lumbridge/donie_dialogue.rs` | [donie-dialogue.md](donie-dialogue.md) | `donie-dialogue` | 322 | `suite::content_dialogues::lumbridge::donie_dialogue` |
| Woodsman tutor (Wilfred) | `world/content/lumbridge/woodsman_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `woodsman-tutor-dialogue` | 1,165 | `suite::content_dialogues::lumbridge::woodsman_tutor_dialogue` |
| Fishing tutor | `world/content/lumbridge/fishing_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `fishing-tutor-dialogue` | 460 | `suite::content_dialogues::lumbridge::fishing_tutor_dialogue` |
| Mining tutor | `world/content/lumbridge/miningtutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `miningtutor-dialogue` | 287 | `suite::content_dialogues::lumbridge::miningtutor_dialogue` |
| Cooking tutor | `world/content/lumbridge/cooking_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `cooking-tutor-dialogue` | 601 | `suite::content_dialogues::lumbridge::cooking_tutor_dialogue` |
| Crafting tutor | `world/content/lumbridge/crafting_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `crafting-tutor-dialogue` | 227 | `suite::content_dialogues::lumbridge::crafting_tutor_dialogue` |
| Prayer tutor | `world/content/lumbridge/prayer_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `prayer-tutor-dialogue` | 368 | `suite::content_dialogues::lumbridge::prayer_tutor_dialogue` |
| Lumbridge Guide | `world/content/lumbridge/lumbridge_guide_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `lumbridge-guide-dialogue` | 1,398 | `suite::content_dialogues::lumbridge::lumbridge_guide_dialogue` |
| Smelting tutor and Varrock Smithing apprentice (`SmithingApparenticeDialogue`) | `world/content/varrock/smithing_apparentice_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `smithing-apparentice-dialogue` | 219 | `suite::content_dialogues::varrock::smithing_apparentice_dialogue` |
| Gee (`GeeDialogue`) | `world/content/lumbridge/gee_dialogue.rs` | [gee-dialogue.md](gee-dialogue.md) | `gee-dialogue` | 396 | `suite::content_dialogues::lumbridge::gee_dialogue` |
| Cook's Assistant: the cook (`LumbridgeCookDialogue`) with `CooksAssistant` | `world/content/lumbridge/lumbridge_cook_dialogue.rs` | [cooks-assistant.md](cooks-assistant.md) | `cooks-assistant` | 1,083 | `suite::content_dialogues::lumbridge::lumbridge_cook_dialogue` |
| Rune Mysteries: Duke Horacio (`DukeHoracioDialogue` and its quest files) with `RuneMysteries` | `world/content/lumbridge/duke_horacio_dialogue.rs`, `rune_mysteries.rs` | [rune-mysteries.md](rune-mysteries.md) | `rune-mysteries` | 901 | `suite::content_dialogues::lumbridge::duke_horacio_dialogue` |
| Rune Mysteries: Sedridor (`WizardTowerPlugin.SedridorDialogue`) | `world/content/wiztower/sedridor_dialogue.rs` | [rune-mysteries.md](rune-mysteries.md) | `sedridor-dialogue` | 894 | `suite::content_dialogues::wiztower::sedridor_dialogue` |
| Rune Mysteries: Aubury (`WizardTowerPlugin.AuburyDialoguePlugin`) | `world/content/wiztower/aubury_dialogue_plugin.rs` | [rune-mysteries.md](rune-mysteries.md) | `aubury-dialogue-plugin` | 752 | `suite::content_dialogues::wiztower::aubury_dialogue_plugin` |
| Wolf Whistle: Pikkupstix (`PikkupstixDialogue`) with `WolfWhistle` | `world/content/taverley/pikkupstix_dialogue.rs`, `wolf_whistle.rs` | [wolf-whistle.md](wolf-whistle.md) | `pikkupstix-dialogue` | 2,058 | `suite::content_dialogues::taverley::pikkupstix_dialogue` |
| Candle seller (`CandleSellerDialogue`) | `world/content/lumbridge/candle_seller_dialogue.rs` | [candle-seller-dialogue.md](candle-seller-dialogue.md) | `candle-seller-dialogue` | 793 | `suite::content_dialogues::lumbridge::candle_seller_dialogue` |
| Slayer masters (`SlayerMasterDialogue`) | `world/content/global/slayer_master_dialogue.rs` | [slayer-master-dialogue.md](slayer-master-dialogue.md) | `slayer-master-dialogue` | 1,470 | `suite::content_dialogues::global::slayer_master_dialogue` |
| Barfy Bill (`BarfyBill`) | `world/content/lumbridge/barfy_bill.rs` | [barfy-bill.md](barfy-bill.md) | `barfy-bill` | 587 | `suite::content_dialogues::lumbridge::barfy_bill` |
| Millie Miller (`MillieMillerDialogue`) | `world/content/lumbridge/millie_miller_dialogue.rs` | [millie-miller-dialogue.md](millie-miller-dialogue.md) | `millie-miller-dialogue` | 805 | `suite::content_dialogues::lumbridge::millie_miller_dialogue` |
| Gillie Groats (`GillieGroatsDialogue`) | `world/content/lumbridge/gillie_groats_dialogue.rs` | [gillie-groats-dialogue.md](gillie-groats-dialogue.md) | `gillie-groats-dialogue` | 882 (with the milk branch through `openArgs`) | `suite::content_dialogues::lumbridge::gillie_groats_dialogue` |
| Men and women (`ManDialoguePlugin`, 18 ids) | `world/content/global/man_dialogue_plugin.rs` | [man-dialogue-plugin.md](man-dialogue-plugin.md) | `man-dialogue-plugin` | 627 | `suite::content_dialogues::global::man_dialogue_plugin` |
| Lumbridge shopkeeper and assistant (`LumbridgeShopKeeperDialogue`) | `world/content/lumbridge/lumbridge_shop_keeper_dialogue.rs` | [lumbridge-shop-keeper-dialogue.md](lumbridge-shop-keeper-dialogue.md) | `lumbridge-shop-keeper-dialogue` | 411 | `suite::content_dialogues::lumbridge::lumbridge_shop_keeper_dialogue` |
| Seth Groats (`SethGroatsDialogue`) | `world/content/lumbridge/seth_groats_dialogue.rs` | [seth-groats-dialogue.md](seth-groats-dialogue.md) | `seth-groats-dialogue` | 116 | `suite::content_dialogues::lumbridge::seth_groats_dialogue` |
| Harlan (melee tutor) | `world/content/lumbridge/harlan_dialogue.rs` | [combat-tutors.md](combat-tutors.md), [harlan-dialogue.md](harlan-dialogue.md) | `harlan-dialogue` | 582 | `suite::content_dialogues::lumbridge::harlan_dialogue` |
| Nemarti (ranged tutor) and GameInstructorPlugin | `world/content/lumbridge/ranged_tutor_dialogue.rs`, `game_instructor.rs` | [combat-tutors.md](combat-tutors.md), [ranged-tutor-dialogue.md](ranged-tutor-dialogue.md) | `ranged-tutor-dialogue` | 715 | `suite::content_dialogues::lumbridge::ranged_tutor_dialogue` |
| Mikasi (magic tutor) | `world/content/lumbridge/magic_tutor_dialogue.rs` | [combat-tutors.md](combat-tutors.md), [magic-tutor-dialogue.md](magic-tutor-dialogue.md) | `magic-tutor-dialogue` | 835 | `suite::content_dialogues::lumbridge::magic_tutor_dialogue` |
| Lumbridge swamp archer (`LumbridgeSwampArcher`) | `world/content/lumbridge/lumbridge_swamp_archer.rs` | [lumbridge-swamp-archer.md](lumbridge-swamp-archer.md) | `lumbridge-swamp-archer` | 192 | `suite::content_dialogues::lumbridge::lumbridge_swamp_archer` |
| Lumbridge swamp monk (`LumbridgeSwampMonk`) | `world/content/lumbridge/lumbridge_swamp_monk.rs` | [lumbridge-swamp-monk.md](lumbridge-swamp-monk.md) | `lumbridge-swamp-monk` | 113 | `suite::content_dialogues::lumbridge::lumbridge_swamp_monk` |
| Lumbridge swamp wizard (`LumbridgeSwampWizard`) | `world/content/lumbridge/lumbridge_swamp_wizard.rs` | [lumbridge-swamp-wizard.md](lumbridge-swamp-wizard.md) | `lumbridge-swamp-wizard` | 156 | `suite::content_dialogues::lumbridge::lumbridge_swamp_wizard` |
| Burthorpe's busy soldiers (`BurthorpeBusySoldierListener`, a listener) | `world/content/asgarnia/burthorpe_busy_soldier_listener.rs` | [burthorpe-busy-soldier-listener.md](burthorpe-busy-soldier-listener.md) | `burthorpe-busy-soldier-listener` | 41 | `suite::content_listeners::asgarnia::burthorpe_busy_soldier_listener` |
| Varrock sawmill operator (`SawmillListener`, a listener) | `world/content/varrock/sawmill_listener.rs` | [sawmill-listener.md](sawmill-listener.md) | `sawmill-listener` | 36 | `suite::content_listeners::varrock::sawmill_listener` |
| Fred's chest (`FredChestListener`, a scenery listener) | `world/content/lumbridge/fred_chest_listener.rs` | [fred-chest-listener.md](fred-chest-listener.md) | `fred-chest-listener` | 22 | `suite::content_listeners::lumbridge::fred_chest_listener` |

Every port also runs the dialogue_dsl, dialogue, plain_dialogue, content_registry and live_world checks that
content-porting.md's Rules list (a listener port: content_listeners instead of content_dialogues).
