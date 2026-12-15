package core.api

import core.game.node.entity.player.Player
import org.json.simple.JSONObject

/** Adapter: the original interface's members. */
interface PersistPlayer : ContentInterface {
    fun savePlayer(player: Player, save: JSONObject)
    fun parsePlayer(player: Player, data: JSONObject)
}
