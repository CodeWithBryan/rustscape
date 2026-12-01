// Stand-in for the listener kit: InteractionListener.onDig's callee. Dig listeners are not in the kit yet: a
// registration fails the case loudly.
package content.global.handlers.item

import core.game.node.entity.player.Player
import core.game.world.map.Location

object SpadeDigListener {
    fun registerListener(location: Location, method: (Player) -> Unit) {
        throw AssertionError("the listener kit has no dig listeners yet (onDig)")
    }
}
