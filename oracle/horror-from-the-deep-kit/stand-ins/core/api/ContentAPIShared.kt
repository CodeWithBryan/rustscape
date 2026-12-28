// The Horror from the Deep builds' replacement for the quest kit's empty ContentAPIShared.kt (itself the content
// kit's replaced): a compile-only stand-in for the ContentAPI member HorrorFromTheDeep's finish calls that the kits
// do not model (sendString; sendItemZoomOnInterface is the content kit's ContentAPIItemZoom.kt). These listener
// corpora register the quest class but never finish it (the quests corpus checks finish); it throws if reached.
// Not a port of ContentAPI.
package core.api
import core.game.node.entity.player.Player

fun sendString(player: Player, string: String, iface: Int, child: Int) {
    throw IllegalStateException("sendString is not modelled")
}
