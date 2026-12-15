# `BlastFurnaceForemanDialogue`

The original `BlastFurnaceForemanDialogue` (`content/region/misc/keldagrim/dialogue/BlastFurnaceForemanDialogue.kt`),
ported to `world::content::keldagrim::blast_furnace_foreman_dialogue` and checked against its own JVM corpus
(`oracle/blast-furnace-foreman-dialogue`, `fixtures/blast-furnace-foreman-dialogue`). Laid out by
`tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md. The furnace itself is
docs/blast-furnace.md.

## Rules for changes

- Run `cargo xtask blast-furnace-foreman-dialogue-oracle --check` (Python, JDK 11), `cargo test -p rs09-server
  --test all -- suite::content_dialogues::keldagrim::blast_furnace_foreman_dialogue suite::content_registry::`, the
  live_world scenario `bfforeman` (tests/live_dialogues) and the explorer target `blast-furnace-foreman-dialogue`.
  Preserve the 2,829 cases (100 designed).
- Keep the original's order in stages 11 to 14: hide the previous part (or open interface 29 at stage 11), submit
  the next part's flashing pulse, then the foreman's line, then `stage++`; stage 17 hides part 13, closes the
  interface, then shows the topics. Every flashing pulse is a `Pulse()` (delay 1) run with
  `pulseManager.run(pulse)` (STANDARD): the next part's pulse stops the previous one, and the last (part 13) keeps
  flashing after the dialogue until something else stops the player's pulses, as in the original.
- Stages 52 to 73 are unreachable (no topic leads there) and ported as written.
- The overlay (`oracle/blast-furnace-foreman-dialogue/stand-ins`) replaces two kit stand-ins for this port only:
  `Pulse.java` (plus the original's no-argument constructor) and `ContentAPIContent.kt` (plus
  `setComponentVisibility` and `submitIndividualPulse`). The recording host's block in oracle/content-kit/hosts.rs
  answers them alike: `submitIndividualPulse` records the delay, then runs the pulse's tick twice.

## What is ported

- The dialogue, every stage: the greeting, "What?" and "Okay.", the four questions, what the furnace is, the plan
  scroll (interface 29 with the stove, pump, gauge and pedals parts, children 2, 14, 15 and 13, flashing in turn), what
  the workers get, the labour shortage, smelting with and without level 60, and the two endings.
- Registration: ClassScanner's DIALOGUE branch (`PORT`, `live: true`), keyed by NPC 2553.
- Live (world/live/ported/blast_furnace_foreman_dialogue.rs): `setComponentVisibility` is
  PacketDispatch.sendInterfaceConfig with the manager's packet counter; `submitIndividualPulse` runs the flashing
  pulse as a STANDARD pulse of the player's pulse manager, its ticks (`flash`) run through the pulse-body chain
  (`Live::foreman_flash_body`).

## The corpus

2,829 cases: 100 designed and 2,729 failure cases. Every path through the stages is walked one Continue at a time
past the menu it starts from, each prefix a case with its last action swept: the greeting and first menu, "Okay.",
what the furnace is (and the three topics after it), the plan (and the three topics after it), what the workers get
(and its three topics), "So I don't actually get paid then?" (and its three topics, the third with `skipPlayer`), the
labour shortage (and its two topics), smelting (level 60 or not) and leaving; then buttons that are no option, a
Continue on another interface, closing mid-plan, talking again, not registered, another id, opened without the NPC,
closed then continued and a female player.

## Services

- `openInterface(player, 29)`, `closeInterface(player)`: the shared `content::Services::api_open_interface` and
  `api_close_interface`.
- `setComponentVisibility(player, 29, child, hide)`: this port's `Host::set_component_visibility`.
- `submitIndividualPulse(player, object : Pulse() { .. })`: this port's `Host::submit_flash_pulse(player, child)`,
  the pulse's tick being `flash`.

## Not covered

- The pulses' scheduling (the corpus runs each pulse's tick twice at its submission; the live world runs it a tick
  later and on every tick) and the stop of one by the next.
- `BlastFurnaceForemanNPC`, the foreman's random chat (docs/blast-furnace.md).
