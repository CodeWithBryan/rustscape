// ContentAPI's hasAnItem and the ContainerisedItem it answers (core/api/ContentAPI.kt), for content that asks
// whether a player owns an item anywhere. A file of its own with nothing a compiler copies out of it, so only the
// ports that call it list it in their provenance. hasAnItem records one call "ContentAPI.hasAnItem" (the player's oid, the ids, the two
// flags) and answers as the original searches: each container in turn (the inventory, the equipment, the active
// bank, then the inactive bank when checkInactiveBank), each id in turn, an id held at least once there (the
// original's containItems: contains(id, 1)); then, when checkPOH, each id in the case's "pohStorage" (the ids stored
// in any POH costume room or bookcase container). The containers are the kit's (core.game.container.Container's
// state from the case); the active bank is getBank() (the secondary when the case sets "useSecondaryBank"). Its
// body is content-api-oracle's; the live world runs the ported body (world/content_api/items.rs has_an_item).
package core.api

import core.game.node.entity.player.Player

class ContainerisedItem(val container: core.game.container.Container?, val itemId: Int) {
    fun remove(): Boolean {
        return this.container?.remove(core.game.node.item.Item(this.itemId, 1)) ?: false
    }
    fun exists(): Boolean {
        return this.container != null && this.itemId > -1
    }
}

@JvmOverloads
fun hasAnItem(player: Player, id: Int, checkInactiveBank: Boolean = false, checkPOH: Boolean = false): ContainerisedItem {
    return hasAnItem(player, arrayOf(id), checkInactiveBank, checkPOH)
}

fun hasAnItem(player: Player, ids: Array<Int>, checkInactiveBank: Boolean = false, checkPOH: Boolean = false): ContainerisedItem {
    oracle.Rec.emit("ContentAPI.hasAnItem", player.oid, ids.toList(), checkInactiveBank, checkPOH)
    val active = player.bank
    val inactive = if (active === player.bankSecondary) player.bankPrimary else player.bankSecondary
    val searchSpace = if (checkInactiveBank) {
        arrayOf(player.inventory, player.equipment, active, inactive)
    } else {
        arrayOf(player.inventory, player.equipment, active)
    }
    for (container in searchSpace) {
        for (id in ids) {
            if (container.held(id) >= 1) {
                return ContainerisedItem(container, id)
            }
        }
    }
    if (checkPOH) {
        val stored = oracle.Oracle.worldValue("pohStorage") as? List<*> ?: emptyList<Any>()
        for (id in ids) {
            if (stored.any { oracle.Rec.n(it) == id }) {
                return ContainerisedItem(core.game.container.Container(player.oid, "pohProxy"), id)
            }
        }
    }
    return ContainerisedItem(null, -1)
}
