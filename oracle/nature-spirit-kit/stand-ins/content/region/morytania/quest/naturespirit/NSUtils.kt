// NSUtils (content/region/morytania/quest/naturespirit/NSUtils.kt) for the Nature Spirit dialogues: the members they
// call, as original text (the attributes, the faith stone's tile, the ghast count). castBloom and activatePouch (the
// listeners' and the ghasts') are compile-only: no dialogue reaches them. A file no other build has
// (oracle/nature-spirit-kit).
package content.region.morytania.quest.naturespirit

import core.api.*
import core.game.node.entity.player.Player

object NSUtils {
    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun flagFungusPlaced(player: Player) { */

    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun flagCardPlaced(player: Player){ */

    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun hasPlacedFungus(player: Player): Boolean { */

    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun hasPlacedCard(player: Player): Boolean { */

    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun onStone(player: Player): Boolean { */

    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun getGhastKC(player: Player): Int { */

    /* ORIGINAL_METHOD content/region/morytania/quest/naturespirit/NSUtils.kt :: fun cleanupAttributes(player: Player){ */

    fun activatePouch(player: Player, attacker: content.region.morytania.handlers.MortMyreGhastNPC): Boolean { throw IllegalStateException("NSUtils.activatePouch is compile-only here") }

    @JvmStatic
    fun castBloom(player: Player): Boolean { throw IllegalStateException("NSUtils.castBloom is compile-only here") }
}
