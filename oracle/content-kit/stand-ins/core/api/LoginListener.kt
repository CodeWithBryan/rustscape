// Stand-in for the LoginListener interface (its one member; ContentInterface, its marker supertype, is not modelled).
package core.api
import core.game.node.entity.player.Player
interface LoginListener {
    fun login(player: Player)
}
