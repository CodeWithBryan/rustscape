package core.api

import core.game.event.BoneBuryEvent
import core.game.event.NPCKillEvent
import core.game.node.entity.player.Player
import org.json.simple.JSONObject

/** Adapter: LoginListener, PersistPlayer and the two Event classes the jobs hook. Not a port. */
interface LoginListener {
    fun login(player: Player)
}
interface PersistPlayer {
    fun savePlayer(player: Player, save: JSONObject)
    fun parsePlayer(player: Player, data: JSONObject)
}
object Event {
    @JvmStatic val NPCKilled = NPCKillEvent::class.java
    @JvmStatic val BoneBuried = BoneBuryEvent::class.java
}
