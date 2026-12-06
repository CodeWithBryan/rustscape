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

## Overview

Scope: everything in the pinned `content/global/skill/cooking` beside
CookingRewrite and its pulses (docs/cooking.md), except the brewing classes
of `fermenting/` (Not ported, below):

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
`UseWithHandler`s 20 and 21; DairyChurnOptionPlugin's "churn" option is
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

## Not ported

- The brewing classes of `fermenting/`: Vat, BrewingListener,
  AppleMushListener, BrewGrowth, KeldaStoutGrowth, CalquatDecant and
  Brewable (they need the persistent timers and the vats' varbits).
- TutorialStage (above).
- FireOptionPotteryPlugin: not bound. PotteryPlugin (docs/crafting-pottery.md)
  registers the same ovens' "fire" option, so the class has no observable
  effect in the live world.
