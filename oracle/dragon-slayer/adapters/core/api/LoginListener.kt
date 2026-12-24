package core.api
import core.game.node.entity.player.Player
/** Adapter: the login listener's shape. */
interface LoginListener : ContentInterface {
    fun login(player: Player)
}
