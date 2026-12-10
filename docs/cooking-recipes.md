# Cooking recipes (`world::cooking_recipes`)

## Rules for changes

- For the cooking recipes (world/cooking_recipes.rs: the item-on-item
  listeners of `content.global.skill.cooking`, the `recipe` package,
  ChocolateBarCutter, MakeStewPlugin, WineFermentingPulse and the `dairy`
  package), run `cargo test -p rs09-server --test all suite::cooking_recipes::`
  and `cargo xtask cooking-recipes-oracle --check`. The corpus
  (`fixtures/cooking-recipes`, 819 cases) compiles the unmodified sources;
  regenerate it with `cargo xtask cooking-recipes-oracle` after changing
  `oracle/cooking-recipes`, never by hand. Keep the quirks listed below
  (the Int/IntArray registration rules, the HashMap orders, the wine
  pulse's ninth call, the churn's button mapping). The live binding is
  world/live/items/cooking_recipes.rs and has no corpus of its own; after
  touching it run the live_world `cookrecipes` scenario.
- For brewing (world/brewing.rs: `fermenting/`'s Brewable, Vat, BrewGrowth,
  KeldaStoutGrowth, BrewingListener, AppleMushListener and CalquatDecant
  but `decantCalquat`), run `cargo test -p rs09-server --test all
  suite::brewing::` and `cargo xtask brewing-oracle --check`. The corpus
  (`fixtures/brewing`, 291 cases, more than 1500 compared operations)
  compiles the unmodified classes; regenerate it with `cargo xtask
  brewing-oracle` after changing `oracle/brewing`, never by hand. Keep the
  quirks listed under "Brewing" below. The live binding is
  world/live/items/brewing.rs with the timers in world/live/farming.rs's
  `Farmed` context; after touching either run the live_world `brewing`
  scenario (and `farming`/`incubator` when `Farmed` changed).

## Overview

Scope: everything in the pinned `content/global/skill/cooking` beside
CookingRewrite and its pulses (docs/cooking.md); the brewing classes of
`fermenting/` are `world::brewing` ("Brewing", below):

| original | here |
|---|---|
| CakeListener, CoconutListener, NettleTeaListener, SaucyKebabListener, SkeweredFoodListener, TeaInteraction (seven lambdas), WatermelonSliceListener | `Listener`, `use_with` |
| DoughMakingListener, its DoughMakeDialogue and `runTask` pulse | `Listener::Dough`, `DoughDialogue`, `Pulse` |
| WineFermentListener, `fermenting.WineFermentingPulse` | `Listener::Wine`, `WinePulse` |
| `recipe/`: `standardMix`, MixHandler (SkillDialogueHandler ONE_OPTION), MixScript, and the twelve lambdas of ChocolateCakeListener, CurryListener, HangoverRecipe, OomlieWrapListener, PieListener, PieShellListener, PizzaListener, PotatoListener, StewListener, ToppingListener | `Recipe`, `Mix`, `mix_script` and the product tables read from the enums |
| ChocolateBarCutter (`UseWithHandler(1973)` on the knife 946) | `chocolate` |
| MakeStewPlugin (`UseWithHandler(2001)` on 28 ranges) | `make_stew` |
| `dairy/`: DairyChurnOptionPlugin, DairyChurnDialogue, DairyChurnPulse, DairyProduct | `churn_*`, `DairyProduct` |

Every call the originals make outside these classes is a `Host` method
with no default.

## Evidence

`oracle/cooking-recipes` compiles the unmodified classes with adapters for
the engine (pinned-text splices of ContentAPI's level, inventory, free-slot
and `runTask` functions) and records 819 cases: each listener and recipe
row at, under and over its level, missing ingredients, no room, the
dialogue buttons (including ones the options do not have), the wine pulse's
calls with the bank and the inventory, the churn's every button by what is
held and the level, and the registrations themselves. `native.rs` replays
them over this module; the suite asserts more than 2500 compared operations.
The corpus does not cover CookingRewrite (docs/cooking.md).

## Kept from the sources

- The Int `onUseWith` overload refuses a pair already taken (its key or
  the flipped key) and throws; the IntArray overload overwrites. Lookup
  tries used-with first, then the flipped pair. No two cooking classes
  collide.
- HashMap iteration orders as the JVM gives them: DoughMakingListener's
  water sources [1929, 1921, 1937], SkeweredFoodListener's [3226, 9978,
  9986, 2876].
- WineFermentingPulse ferments on its ninth call, by the draw, in the
  inventory, else the bank, else nowhere.
- DairyChurnDialogue's buttons are the interpreter's `button - 1`.
- MakeStewPlugin opens the dialogue key 43989, which no plugin registers.

## Live world

Bound in `world/live/items/cooking_recipes.rs`: the listener classes are
defined at their place in the class scan (`items/everyday.rs`, after the
herblore classes); ChocolateBarCutter and MakeStewPlugin are
`UseWithHandler`s 21 and 22; DairyChurnOptionPlugin's "churn" option is
`SceneryPlugin::Churn`; DoughMakeDialogue is a native DialogueFile;
MixHandler is a skill dialogue handler and MixScript a WEAK queued script;
the `runTask` pulses run in the player's pulse manager and
WineFermentingPulse on the world pulser. The live_world `cookrecipes`
scenario checks the dough dialogue, a pie shell, two berry pies through
the mix chatbox, a pizza, a skewer, watermelon slices, the chocolate
cutter, wine, the churn's butter at 35931 and a pie baked on the Range
36973.

Differences from the original, by name:

- DoughMakingListener for a player who has not completed the tutorial ends
  in `TutorialStage.load`, which is not ported: refused before anything
  changes.
- WineFermentingPulse of a player who logged out ends; the original keeps
  changing the logged-out player's containers, which are not saved again.

## Brewing

`world/brewing.rs` ports `fermenting/`: Brewable (the eleven rows),
BrewingStage, BrewingVat (Keldagrim 736, Port Phasmatys 737, their barrels
at +2), Vat (`addTheStuff`, `addIngredient` and its SOFT script, `addYeast`,
`brew`/`internalBrew`, `turnValve` and its scripts, `levelBarrel`,
`drainBarrel`, `updateVat`), BrewGrowth (`PersistTimer(36000,
"cooking:brewing", isSoft)`: `onRegister`'s catch-up, `save`, `parse`,
`run`, `getVat`; the vat map is [`Brewing`], kept on the timer),
KeldaStoutGrowth (`PersistTimer(500, "cooking:brewing-kelda")`) with
KeldaBypasses, BrewingListener's ten registrations, AppleMushListener's two
and its mushing script, and CalquatDecant's tables, `getKeg`, `isKeg`,
`getDoseByKeg`, `isMature`, `getKegByDose`, `combineKegs` and
`pourIntoGlass`. Every queued lambda is a `Script` run with its stage.

Evidence: `oracle/brewing` compiles the seven unmodified classes with
IntType, Script.kt, core.api.Container and TickUtils against recording
adapters and records 291 cases: the registrations; water, malt and every
ingredient at, below and without its level and amount, in both breweries
and elsewhere; each queued script stage by stage (with items taken away
between stages); The Stuff; yeast on every vat; whole brews with the
timer's rolls (no step, bad, done, mature, with The Stuff); the valve at
every stage; levelling eighteen barrel values with a glass and a keg and
the "Level" option's repeating script; draining; Kelda Stout from hops to
the barrel and its timer; login parse and catch-up (overdue cycles, the
`secondsToTicks` overflow, more than `Int.MAX_VALUE` seconds) and every
parse failure; the `::brew` command's body; apple mushing at the three
barrels and its failures; the tap; the keg tables, `combineKegs` and
`pourIntoGlass`.

Kept from the sources:

- Water and malt set the vat's varbit only: the Vat's own stage stays
  EMPTY until an ingredient is mixed, so the valve of a watered vat says
  "Nothing interesting happens." and the timer drops such a vat.
- Kelda hops in Port Phasmatys answer "Nothing interesting happens.";
  Kelda Stout lives in varbit 736 alone (KeldaStoutGrowth adds one per run
  from 69 and stops at 71), and a second yeast registers a second timer.
- `levelBarrel` of a spoiled (1, 2) or watered (4) barrel throws (the
  brewable index -1); a mature Kelda Stout barrel throws on its glass.
- `catchUp` runs `cycles + 1` brews, stopping at the first false; a gap of
  more than about 24 days of seconds overflows `secondsToTicks` and runs
  none; more than `Int.MAX_VALUE` seconds runs 1025.
- `parse` keeps what it read before a failure; a repeated ordinal keeps the
  first row.

Live (`world/live/items/brewing.rs`): BrewingListener and AppleMushListener
are defined from the class scan; their lambdas run on the registry's
use-with and option paths, the scripts are `Queued::Brewing`, and the two
timers run through `world/live/farming.rs`'s `Farmed` context (resolved
by identifier when a save is parsed; BrewGrowth's parse writes the vats'
varbits into the save's projected varps and queues the catch-up's
messages). The live_world `brewing` scenario plays Port Phasmatys'
brewery (the vat 7495 at 3679, 9961, the barrel 7432 at 3679, 9960, the
valve 7443, the apple barrel 7403): water, malt, four Hammerstone hops and
yeast in the vat (varbit 737 1, 2, 4, 5), the valve refused while it
ferments and the logout save's BrewGrowth row; a save whose vat is done
(varbit 7), the valve filling the barrel with 8 pints (varbit 739 15,
Cooking xp), a glass poured and a calquat keg levelled through "Level";
and four cooking apples mushed into a bucket of apple mush.

Differences from the original, by name:

- A queued script reads its vat from the running BrewGrowth when it runs
  (the original keeps the Vat object it captured); they differ only if the
  timer dropped the vat in between, which needs an empty vat and barrel.
- The `::brew` command (MiscCommandSet) is not bound live: the command
  host refuses its timer by name.

## Not ported

- CalquatDecant's `decantCalquat` (its HashMap order is by identity
  hash); DecantListener is installed and refuses it by name while a keg is
  held (docs/equipment-registers.md).
- TutorialStage (above).
- FireOptionPotteryPlugin: not bound. PotteryPlugin (docs/crafting-pottery.md)
  registers the same ovens' "fire" option, so the class has no observable
  effect in the live world.
