# The jobs system (`world::jobs`)

Scope: the pinned `content/global/activity/jobs/**`: `JobManager` (its
login listener with the BoneBuried and NPCKilled hooks, its PersistPlayer
save and parse, `getInstance`, `generate`, `getAssignmentMessage`,
`turnInItems`, `rewardPlayer`, `hasReachedJobLimit`), the ServerStore
archive "daily-jobs-tracking" it counts the day's jobs in,
`WorkForInteractionListener` ("work-for" on the thirteen employers),
`TaskListReadListener` ("read" on the task list, 13464),
`StartJobDialogueFile`, `CheckJobDialogueFile` and the job tables
(`ProductionJobs`, `CombatJobs`, `BoneBuryingJobs`, `Employers`,
`JobType`, `GatheringJob`).

| original | here |
|---|---|
| `JobManager` and `getInstance` | `Manager`, `Inst`, `get_instance` |
| `generate`, `getAssignmentMessage`, `turnInItems`, `rewardPlayer`, `hasReachedJobLimit` | `generate`, `assignment_message`, `turn_in_items`, `reward_player`, `has_reached_job_limit` |
| the login listener and its two hooks | `login`, `bone_buried`, `npc_killed` |
| `savePlayer`, `parsePlayer` | `save_player` (`save_values`), `parse_player` |
| WorkForInteractionListener, TaskListReadListener | `work_for`, `read_task_list` |
| StartJobDialogueFile, CheckJobDialogueFile | `FileKind`, `start_handle`, `check_handle`, `file_handle` |
| ProductionJobs, CombatJobs, BoneBuryingJobs, Employers | `PRODUCTION`, `COMBAT`, `BONE_BURYING`, `Employer`, `Job` |

## Rules for changes

- Run `cargo xtask jobs-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::jobs::`. Preserve the 371 cases (4258
  operations). After changing the live binding run the live_world `jobs`
  scenario.
- Keep the original's quirks: `getInstance` answers the stored
  "job-manager" attribute or a fresh manager nothing keeps; `generate`
  writes the job to the instance but the amount to `this`, and `original`
  is the instance's amount; the parse runs before the login listener
  stores a new manager, so a parsed job is dropped (jobs do not survive a
  relog); `savePlayer` sets its four "/save:jobs:..." attributes after the
  attributes were written, so the file lags one save; a plane-0
  ZoneBorders checks no plane; CheckJob's "I needed ..." pluralizes by the
  remaining amount but prints the original; a topic that skips the player
  line is handled again at once; each login adds its own two hooks (a
  player logged in twice counts a kill twice); the WorkFor lambda is
  `$defineListeners$2`.

## Evidence, and what it does not show

- `fixtures/jobs/oracle.jsonl` (371 cases, 4258 operations) is recorded
  by `oracle/jobs/generate.py` (`cargo xtask jobs-oracle`): the eleven
  classes above with `DialUtils.kt`, `DialogueTopic.kt`,
  `FacialExpression.java` and `DialogueConst.kt` compiled unchanged
  (JDK 11) over recording adapters (ContentAPI, the player and NPC, the
  ServerStore, the events, Kotlin's `Random.Default` and
  `RandomFunction`; scope in the provenance). `tests/jobs.rs` replays
  every case over this module: every employer's offers, every job's
  messages, both files' branches, rewards, hooks, save and parse.
- Not established by the corpus: the dialogue interpreter's components,
  the interaction listeners' registry, the event dispatch.

## Live world

`world/live/items/jobs.rs` binds the module when the content scan names
the classes: JobManager's login listener (managers kept in `Inner.jobs`,
dropped at logout), its hooks (`LiveHook::JobsBoneBuried`,
`JobsNpcKilled` on BoneBuryEvent and NPCKillEvent), its save (the four
attributes set after the save is written, as the original; the parse
answers nothing, as the original drops it), "work-for" on the employers,
"read" on the task list and the two files as native DialogueFiles.
`JobAssignmentEvent` is dispatched to the player's hooks. The binding
has no JVM corpus of its own.

live_world `jobs`: see the scenario's module doc
(`crates/server/tests/live_world/jobs.rs`): a job taken from Aggie,
handed in and paid; a chicken job taken from the Ranged tutor and a kill
counted by the NPCKilled hook.

Dialogue explorer: `crates/headless/explore/jobs.toml` walks StartJobDialogueFile
through "work-for" (option slot 3) on Aggie, the Ranged tutor and the
Woodcutting tutor (task list offered, taken, refused with a full inventory;
a job given). CheckJobDialogueFile needs a job held in memory, which no
save can give, so the live_world `jobs` scenario covers it.

## Not ported

- The "daily-jobs-tracking" archive in the live world is this world's,
  in memory: never read from or saved to the ServerStore files, never
  cleared (`ServerStore.clearDailyEntries`, the daily reset, is not
  ported), so the live limit lasts until restart.
- Artificial players (`isArtificial`): no live player is one.
- The Lumbridge achievement diary's JobAssignmentEvent hook (the diary is
  not ported here).
