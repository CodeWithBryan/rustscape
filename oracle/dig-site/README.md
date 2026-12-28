# The Dig Site's overlay

`stand-ins/` is a copy of the quest kit's overlay (oracle/quest-kit/stand-ins) whose PacketDispatch also has
`sendModelOnInterface` (recorded "model"), which TheDigSite.finish calls: every Dig Site dialogue corpus compiles
the unchanged TheDigSite.kt (its companion's constants), so each passes `overlay=ROOT / 'oracle/dig-site/stand-ins'`.
A copy, as oracle/reldo-dialogue's, so that no other quest-kit port's provenance changes. Keep it in step with the
quest kit's overlay when that changes (each Dig Site corpus's provenance then changes).
