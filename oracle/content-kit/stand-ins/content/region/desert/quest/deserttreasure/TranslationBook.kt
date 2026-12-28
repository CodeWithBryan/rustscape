// Compile-only stand-in for TranslationBook (content/region/desert/quest/deserttreasure/TranslationBook.kt): the
// Archaeologist's "Read book" names its companion's `display` as the book callback, which the BookInterface stand-in
// records and never runs; calling it throws.
package content.region.desert.quest.deserttreasure

import core.game.node.entity.player.Player

class TranslationBook {
    companion object {
        fun display(player: Player, pageNum: Int, buttonID: Int): Boolean {
            throw IllegalStateException("TranslationBook.display is not run by the kit")
        }
    }
}
