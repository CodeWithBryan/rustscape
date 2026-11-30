# Ironman manager and canonical player values

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- Canonical players now own a value-attribute store and a real Ironman manager.
  Capture the actual player for attribute views; raw key presence includes null
  and false. Typed integer reads preserve wrong-type failures and original null
  defaults. Generic object-valued attributes/profile parsing remain separate;
  do not introduce untraced object-to-player cycles through that store. Trace the
  Ironman manager's actual final player field once per object, including exposed
  manager roots after disconnect; it must release after its last external view.
  Run ironman/owned_player, all ownership/container/listener/world/ground suites
  and fresh ironman-oracle plus affected existing corpora. The81 complete original
  cases preserve nullable modes, ordinal thresholds, aliases and message callback
  reentry/failure. No manager/field guard spans message or other host callbacks.

## Overview

`player/ironman.rs` ports the complete pinned IronmanManager and IronmanMode
behavior. Modes keep the original ordinal and icon order. A null mode is still
different from NONE; isIronman therefore returns true, while a restriction check
can fail when reading its ordinal. NONE short-circuits a null threshold. Messages
retain their actual player receiver and execute without a manager guard held.
Reentrant mode changes and failures retain their completed prefixes.

The 81-case JVM corpus compiles both complete unchanged original classes. The
Player adapter forwards only sendMessage to the explicit recording callback.
It compares defaults, nulls, every threshold, icons, aliases, message reentry and
failure. Run `cargo xtask ironman-oracle --check --python PYTHON --java-home JDK11`
and `cargo test -p rs09-server --test all -- suite::ironman:: suite::owned_player::`.

Each canonical player owns its actual manager. The manager's final player field
is an internal graph edge counted once per native object. An exposed manager
retains the original disconnected player rather than a newly reused wire index;
dropping it releases that graph. Attribute views similarly retain the actual
player and access its existing GameAttributes implementation. Null and false
keys both count as present; integer reads preserve null defaults and type errors.

The current canonical attribute API exposes typed integer/boolean/null mutation
needed by this integration. General object-valued attributes and their complete
ownership metadata, profile parsing/saving and other Entity services remain open.
No untraced arbitrary object setter is exposed on the canonical field.
