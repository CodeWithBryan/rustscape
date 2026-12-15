# Gnome Restaurant (`world::gnome_restaurant`)

Scope: the pinned `content/minigame/gnomecooking` package, all 26 files: the batta, bowl, cocktail and crunchy
sub-recipes (their cookers, fillers, garnishers, prepare handlers, the four ComponentPlugins 434 to 437,
CocktailShakerHandler, CocktailFinisher and PourMixerPlugin), GnomeCookingJob, GnomeTipper, GnomeCookingConstants,
GCCompletionDialogue, DeliveryBoxHandler, GCRewardTokenHandler with RewardTokenActivationDialogue and its
DeliveryPulse; and the stronghold's `content/region/kandarin/gnomestronghold/dialogue` AluftGianneSnrDialogue
(the tutorial stages, `getJob`, GnomeRestaurantPulse), AluftGianneJrDialogue and BlurberryDialogue.
NPCTalkListener's delivery branch (which opens GCCompletionDialogue) is `world::npc_classes::talk`.

| original | here |
|---|---|
| the class scan's registrations (`newInstance`) | `scan`, `define` (`UseClass`, `OptionClass`, `Iface`, `Dialogue`) |
| the UseWithHandlers (cookers, fillers, garnishers, the chocolate bomb) | `use_with` |
| the item OptionHandlers (prepare, mix-cocktail, add-ingreds, pour, the box's check, the token's check and activate) | `option` |
| the ComponentPlugins' `open` and `handle` | `interface_open`, `interface_button` (`*_recipe`, `poured`) |
| the cookers' pulses, GnomeRestaurantPulse, DeliveryPulse | `Pulse` / `PulseKind` (`update`, `pulse`) |
| GCCompletionDialogue's `handle` | `completion` |
| the four DialoguePlugins | `Talk` (`open`, `handle`), `get_job`, `send_charges` |
| GnomeCookingJob, GnomeTipper's tables | `JOBS`, `job_ordinal`, `EASY_TIPS`, `HARD_TIPS`, `tips` |
| every outside call | `Host` |

## Rules for changes

- Run `cargo xtask gnome-restaurant-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::gnome_restaurant::`; the live binding runs live_world's `gnomerestaurant`. Preserve the 432 cases (1431
  operations).
- Keep the original's quirks: `getJob` adds the Aluft Aloft box when neither the inventory nor the bank holds one,
  even when a job is already held ("You already have a job."); the job is drawn with `Array.random()` over all
  fifteen jobs until one of the asked level comes up, then the item from AluftGianneSnrDialogue's own 20-item
  `gnomeItems` (GCRewardTokenHandler's 13-item list is the deliveries'); the job attributes are not saved (only
  the tutorial stage, points and charges are); GnomeRestaurantPulse runs for 6 (easy) or 11 (hard) minutes of
  wall clock, sends the minutes left (truncated) on each even minute once, and at expiry removes the ordinal, the
  complete flag and the needed item; GCCompletionDialogue removes the needed item and adds the tip without
  checking either result, adds three points, gives the token (9474) only at exactly twelve points and a charge at
  every later multiple of twelve (charges stop rising at ten); the tip tables are persistent lists shuffled in
  place by each `rollWeightedChanceTable`; RewardTokenActivationDialogue checks the charges before the free slots,
  draws each food with `Array.random()`, and DeliveryPulse's delay is `RandomFunction.random(15, 30)`; the
  `colorize("%R...")` messages keep the original's trailing space.

## Evidence, and what it does not show

- `fixtures/gnome-restaurant/oracle.jsonl` (432 cases, 1431 operations) is recorded by
  `oracle/gnome-restaurant/generate.py` (`cargo xtask gnome-restaurant-oracle`): the 26 package files and the
  three stronghold dialogues compiled unchanged with Kotlin 1.8.20/JDK 11 over recording adapters (the
  provenance's `scope` lists them; `GlobalScope.launch`, `System.currentTimeMillis` and `Array.random()` are
  same-package stand-ins answering declared state). The cases: every class's registration; every use handler
  (with the cooker's item gone and a full inventory); every interface's open and every button (made, level too
  low, an exact or missing ingredient, no spice, no half-made item, another button); every option; the
  completion for all fifteen jobs and the points and charge variants; every dialogue stage of Snr, Jr and
  Blurberry with `getJob` and the timer's pulses; the activation's charges. `tests/gnome_restaurant.rs` replays
  every case over this module.
- What it does not establish: the use-with dispatch, the dialogue interpreter, the interfaces, NPCTalkListener,
  the pulse runner or a real clock in a world.

## Live world

`world/live/items/gnome_restaurant.rs`: the UseWithHandlers as use-with handlers 70 to 79 (`items/milking.rs`
dispatches them; `items/use_with.rs` lets them through its movement refusal), the item OptionHandlers as native
option handlers (`items.rs`'s chain), the ComponentPlugins as native component objects (`buttons.rs`), the four
DialoguePlugins as native plugins, GCCompletionDialogue as a native DialogueFile opened by NPCTalkListener's
delivery branch (`live/subclasses.rs`), the pulses as world pulses (bodies in live/host.rs's chain, forgotten when
their player leaves). Named deviations: `GlobalScope.launch` in `getJob` runs its block at once on the world
thread; the ComponentPlugins' `open` runs in this binding's interface opener (the only openers of 434 to 437),
not from the interfaces' context; a pulse whose player left stops; `setAttribute`'s AttributeSetEvent is not
dispatched.

Dialogue explorer: `crates/headless/explore/gnome-restaurant.toml` (Aluft Gianne Snr at the tutorial stages and
with the tutorial done, Aluft Gianne Jr before and after the tutorial starts, Blurberry at the fruit blast stages and
after the tutorial; 12 targets, 13 paths, all ok).

live_world `gnomerestaurant`: `gcdeliver` (the tutorial done, nine points, every job item held) takes an easy
job from Aluft Gianne Snr, checks it on the Aluft Aloft box, is teleported (`::tele`) to the job's gnome and
delivers: "Thank you!", the item taken, the coin tip, the food delivery token with its message, the token's
check ("You have 0 redeemable charges."), twelve points saved; `gctoken` (one charge) activates one charge and
DeliveryPulse brings one of the deliveries' food, the charge spent in the save; `gccocktail` (Cooking 10) mixes a
fruit blast on the cocktail interface (the shaker's "Mix-cocktail", button 23: the fruit and shaker taken, the mix
and Cooking experience). No live check covers the battas, bowls, crunchies, the cookers on the range, pouring,
the tutorial stages, Aluft Gianne Jr, Blurberry, hard jobs or the job timer's expiry.

## Not ported

Nothing in the package is refused by name. The dialogue census (`tools/dialogue_census.py`) does not yet list
these dialogues as ported (they have no kit `PORT`).
