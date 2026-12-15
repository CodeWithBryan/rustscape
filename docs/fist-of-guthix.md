# Fist of Guthix: ladders and Reggie's rewards (`world::fist_of_guthix`)

Scope: the three `@Initializable` classes of the pinned
`content/minigame/fog/**`: `FogInteractionHandler` (the ladders 30204 and
30203 with its `ClimbPulse`), `FOGRewardsInterface` (the rewards interface
732) and `ReggieDialogue` (7601). The game itself is not part of it:
`FOGActivityPlugin` is not `@Initializable` at this revision (the original
never registers it, so there are no rounds, no lobby or waiting zones and no
"enter" option on 30204), and `FOGLobbyZone`, `FOGWaitingZone` and
`FOGPlayer` are only reached from it.

| original | here |
|---|---|
| FogInteractionHandler `handle` (30204, 30203) | `ladder_handle` |
| ClimbPulse `pulse` (faceLocation, `ClimbActionHandler.climbLadder`) | `climb_arrive` |
| FOGRewardsInterface `handle`, `handleOpcode`, `handleBuyOption`, the 35 `ShopItem`s | `rewards_handle`, `shop_item`, `SHOP` |
| ReggieDialogue `newInstance`, `open`, `handle` | `reggie_new_instance`, `reggie_open`, `reggie_handle`, `Reggie` |

## Rules for changes

- Run `cargo xtask fist-of-guthix-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::fist_of_guthix::`. Preserve the 244 cases
  (901 operations). After changing the live binding run the live_world
  `fistofguthix` scenario. After changing a caller of
  `FOGGlovesManager.updateCharges` (`items::everyday::fog_update_charges`)
  run `cargo test -p rs09-server --test all suite::global_items2::` and the
  live_world `foggloves` scenario.
- Keep the original's quirks: a button the interface does not name logs
  "Unhandled button ID for FOG interface: N" at WARN and returns true; a
  purchase the tokens do not cover says nothing; the value and examine
  lines drop "100" from the item's name or examine; ReggieDialogue's
  `newInstance` registers the rewards interface again (each dialogue
  instance re-registers 732); with `allow_token_purchase` the token
  purchase adds the tokens before it removes the coins (and the coins are
  checked with `containsItem`), otherwise Reggie offers only two options;
  ClimbPulse faces the ladder before it climbs.

## Evidence, and what it does not show

- `fixtures/fist-of-guthix/oracle.jsonl` (244 cases, 901 operations) is
  recorded by `oracle/fist-of-guthix/generate.py` (`cargo xtask
  fist-of-guthix-oracle`): the three classes compiled unchanged with Kotlin
  1.8.20 (JDK 11) over recording adapters (scope in the provenance).
  `tests/fist_of_guthix.rs` replays every case over this module.
- Not established by the corpus: the movement pulse's walk,
  `ClimbActionHandler.climbLadder` itself (the live world's
  `global_handlers::climb`, with SpecialLadders FOG_ENTER and FOG_LEAVE),
  the interface's packets.

## Live world

`world/live/items/fist_of_guthix.rs` binds the module when
`scan.initializable` names the classes: FogInteractionHandler as a
PluginInteractionManager OBJECT plugin (asked in `live/scenery.rs` for
30204 and 30203; its ClimbPulse is a movement pulse to the ladder whose
arrival is `Deferred::FogClimb`), FOGRewardsInterface as the component
plugin of 732 (`live/buttons.rs`), and ReggieDialogue (7601).
`allow_token_purchase` is read from the world settings (false in the
template's default.conf). The binding has no JVM corpus of its own.

Dialogue explorer: `crates/headless/explore/fist-of-guthix.toml` (Reggie:
the shop and "Nevermind."; 2 paths, all ok).

live_world `fistofguthix`: see the scenario's module doc
(`crates/server/tests/live_world/fist_of_guthix.rs`).

## The gloves in the live world

FOGGlovesListener (`inspect` on 12856..12865, installed through
`items/everyday.rs` `INSTALLED`) and `FOGGlovesManager.updateCharges`
(`global_items2::gloves::fog_update` over `Everyday`, reached through
`items::everyday::fog_update_charges`) are live. The charge is the native
item's (`Item.charge`, saved with the equipment). Every caller is joined:

- runecrafting (`items/runecrafting.rs` `fog_charges`: the air, water and
  earth gloves at their altar; the experience is scaled by the charges
  used),
- fishing (the gathering service `FogGlovesUpdateCharges` in
  `items/woodcutting.rs`: swordfish and shark gloves),
- slayer (`slayer.rs` `update_fog_charges`: a dragon task's kill with the
  dragon slayer gloves),
- the drop tables' herb slot (`combat/death.rs` `Looting`: the roll counts
  its calls and treats the gloves as gone once the count reaches their
  capped charge, then the calls run in order on the worn gloves after the
  roll).

live_world `foggloves`: inspect caps a fresh pair at 100, two crafts at
the air altar with 7-charge air gloves (50 xp for 5 essence, then the
gloves crumble with 2 charges left: 35 xp). The JVM corpus is
`fixtures/global-items2` (the `fog gloves` group: inspect and
`updateCharges`); the callers' own corpora record the call.

## Not ported

- The Fist of Guthix game (FOGActivityPlugin, FOGLobbyZone,
  FOGWaitingZone, FOGPlayer): not registered by the original at this
  revision, so nothing is installed.
- How a player earns tokens: the game (above) is the only source, so the
  gloves come only from Reggie's shop bought with saved tokens.
