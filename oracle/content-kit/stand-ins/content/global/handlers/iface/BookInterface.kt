// Stand-in for BookInterface (content/global/handlers/iface/BookInterface.kt), for content that opens a book: the
// book component the caller names (FANCY_BOOK_3_49 is the original's value, 49) and `openBook`, recorded as
// "BookInterface.openBook" (the player's oid, the component, the display callback's class) and not run: the book
// interface and its pages are their own port (world::books). A plain val, so no compiler copies it into a caller and
// only the ports that load this class list it in their provenance.
package content.global.handlers.iface

import core.game.node.entity.player.Player

class BookInterface {
    companion object {
        @JvmField val FANCY_BOOK_3_49 = 49

        fun openBook(player: Player, bookComponent: Int, displayCallback: (player: Player, pageNum: Int, buttonId: Int) -> Boolean) {
            oracle.Rec.emit("BookInterface.openBook", player.oid, bookComponent)
        }
    }
}
