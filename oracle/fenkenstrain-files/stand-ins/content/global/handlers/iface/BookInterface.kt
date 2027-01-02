// Stand-in for BookInterface (content/global/handlers/iface/BookInterface.kt) in the fenkenstrain-files build only
// (it replaces the content kit's stand-in of this path there): the kit's `openBook` and FANCY_BOOK_3_49, and
// `pageSetup`, recorded as "BookInterface.pageSetup" (the player's oid, the component, the title, the number of page
// sets, the pagination flag) and not run: the book interface is its own port (world::books), which the live world
// runs. PageSet, Page and BookLine are the original's text.
package content.global.handlers.iface

import core.game.node.entity.player.Player

class BookInterface {
    companion object {
        @JvmField val FANCY_BOOK_3_49 = 49

        fun openBook(player: Player, bookComponent: Int, displayCallback: (player: Player, pageNum: Int, buttonId: Int) -> Boolean) {
            oracle.Rec.emit("BookInterface.openBook", player.oid, bookComponent)
        }

        fun pageSetup(player: Player, bookComponent: Int, title: String, contents: Array<PageSet>, hasPagination: Boolean = true) {
            oracle.Rec.emit("BookInterface.pageSetup", player.oid, bookComponent, title, contents.size, hasPagination)
        }
    }
}

/* ORIGINAL_METHOD content/global/handlers/iface/BookInterface.kt :: class PageSet(vararg pages: Page) { */

/* ORIGINAL_METHOD content/global/handlers/iface/BookInterface.kt :: class Page(vararg lines: BookLine) { */

/* ORIGINAL_LINE content/global/handlers/iface/BookInterface.kt :: class BookLine( */
    /* ORIGINAL_LINE content/global/handlers/iface/BookInterface.kt :: val message: String, */
    /* ORIGINAL_LINE content/global/handlers/iface/BookInterface.kt :: val child: Int */
)
