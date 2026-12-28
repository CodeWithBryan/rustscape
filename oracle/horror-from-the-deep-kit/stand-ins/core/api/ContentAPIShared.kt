// The Horror from the Deep builds' replacement for the quest kit's empty ContentAPIShared.kt (itself the content
// kit's replaced): compile-only stand-ins for the ContentAPI members HorrorFromTheDeep's finish calls (sendString,
// sendItemZoomOnInterface). These listener corpora register the quest class but never finish it (the quests corpus
// checks finish); each throws if reached. Not a port of ContentAPI.
package core.api
import core.game.node.entity.player.Player

fun sendString(player: Player, string: String, iface: Int, child: Int) {
    throw IllegalStateException("sendString is not modelled")
}

fun sendItemZoomOnInterface(player: Player, iface: Int, child: Int, item: Int, zoom: Int = 230) {
    throw IllegalStateException("sendItemZoomOnInterface is not modelled")
}
