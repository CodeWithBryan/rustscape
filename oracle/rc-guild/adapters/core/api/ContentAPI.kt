@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import oracle.W

/** Adapters: every ContentAPI call the guild's classes make, recorded; answers come from the declared state. */
fun getStatLevel(entity: Entity, skill: Int): Int = entity.skills.getStaticLevel(skill)
fun sendMessage(player: Player, message: String) { W.emit("message", player.name, message) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", player.name, message) }

@JvmOverloads
fun face(entity: Entity, toFace: Node, duration: Int = -1) {
    W.emit("face", entity.name, W.nodeLabel(toFace), duration)
}

@JvmOverloads
fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleport", entity.name, W.loc(loc), type.name)
    return true
}

fun animateScenery(obj: Scenery, animationId: Int) { W.emit("animateScenery", obj.id, W.loc(obj.location), animationId) }
fun openInterface(player: Player, id: Int) { W.emit("openInterface", player.name, id) }
fun openSingleTab(player: Player, component: Int) { W.emit("openSingleTab", player.name, component) }
fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) { W.emit("ifaceText", player.name, iface, child, string) }
fun setComponentVisibility(player: Player, iface: Int, child: Int, hide: Boolean) { W.emit("ifaceHide", player.name, iface, child, hide) }

fun <T> getAttribute(entity: Entity, attribute: String, default: T): T = W.attr(entity.name, attribute, default)
fun <T> setAttribute(entity: Entity, attribute: String, value: T) { W.setAttr(entity.name, attribute, value) }
fun removeAttribute(entity: Entity, attribute: String) { W.removeAttr(entity.name, attribute) }

fun amountInInventory(player: Player, id: Int): Int = player.inventory.total(id)

@JvmOverloads
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    val ok = player.inventory.remove(it.id, it.amount)
    W.emit("removeItem", player.name, it.id, it.amount, container.name, ok)
    return ok
}

/** The inventory's or the equipment's `replace(item, slot)` (the guild never passes a current item). */
@JvmOverloads
fun replaceSlot(player: Player, slot: Int, item: Item, currentItem: Item? = null, container: Container = Container.INVENTORY): Item? {
    val previous = W.replaceSlot(player.name, container.name, slot, if (item.id == 65535 || item.amount <= 0) null else item)
    W.emit("replaceSlot", player.name, container.name, slot, item.id, item.amount, previous?.id)
    return previous
}

fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) {
    W.emit("input", player.name, type.name, prompt)
    W.input = handler
}
