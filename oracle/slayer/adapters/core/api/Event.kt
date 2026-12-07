package core.api

import core.game.event.*

/** Adapter: the one event class the slayer manager hooks. */
object Event {
    @JvmStatic val NPCKilled = NPCKillEvent::class.java
}
