# JossikDialogue

The original JossikDialogue (`content/region/fremennik/lighthouse/dialogue/JossikDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/jossik-dialogue`, `fixtures/jossik-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(JOSSIK_1334, NPC, "talk-to")` opening `JossikDialogueFile`: with the rusty casket or `/save:needs-casket` the casket talk (`/save:god_books:access` set, the casket read as Saradomin, Zamorak or Guthix with its "are you REALLY sure?" loop, the casket swapped for that god's damaged book and `GlobalData.godBook` set); otherwise the shop (`openNpcShop`) and the prayerbooks (lost completed or damaged books given back, a damaged book of an uncompleted god sold for 5,000 coins with its no-coins and no-space lines). The book options are `only_if` on `hasCompletedGodBook`. Registered live.

## The corpus

`cargo xtask jossik-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/jossik-dialogue`; `cargo test -p rs09-server --test all
suite::content_listeners::lighthouse::jossik_dialogue` replays it natively. 63 designed cases (every branch, each god, each book bought, lost books returned, no coins, no space) and 1,312 failure cases: 1,375. The kit is `oracle/horror-from-the-deep-kit` loaded with `god_book=True` (GodBook.java compiled with its `Container`/`Item`/`GlobalData` stand-ins).

## Services

Host `jossik_god_book`/`jossik_set_god_book`/`jossik_completed_god_book` (the save's `globalData.godBook` and `godBooks`), `jossik_book_name` (the item's name), `openNpcShop`, `hasAnItem`, `inInventory`, `freeSlots`, `addItem`, `removeItem`, `setAttribute`.

## Not covered

The god book pages and preaching (`GodBookPlugin`, `GodBookListeners`) are not ported, so `hasCompletedGodBook` is never true in live play yet; the corpus sets it.

## Rules for changes

- Run `suite::content_listeners::lighthouse::jossik_dialogue` and `cargo xtask jossik-dialogue-oracle --check` (JDK 11); preserve the 1,375 cases.
- `GodBook` ordinals are the original enum's: HOLY_BOOK 0 (3840/3839), BOOK_OF_BALANCE 1 (3844/3843), UNHOLY_BOOK 2 (3842/3841).
- The quest's own rules are in docs/horror-from-the-deep.md.
