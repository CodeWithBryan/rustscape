// The quest kit's copy of the content kit's ContentAPIContent.kt (oracle/content-kit/stand-ins/core/api/): its text
// unchanged but for inInventory, getVarp and freeSlots, which this overlay's ContentAPI.kt defines instead (Java quest
// content reaches them through ContentAPIKt). Keep it in step with the kit's file.
// ContentAPI members the ported content calls beyond the dialogue-dsl adapter (oracle/dialogue-dsl/Adapters.kt's
// core/api/ContentAPI.kt), inserted from the pinned ContentAPI.kt at generation time: isQuestComplete and
// sendGraphics. Top-level functions of package core.api, as in the original; their callees are stand-ins.
package core.api

import content.data.Quests
import core.game.node.entity.player.Player
import core.game.world.map.Location
import core.game.world.update.flag.context.Graphics

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun isQuestComplete(player: Player, quest: Quests): Boolean { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun <G> sendGraphics(gfx: G, location: Location) { */

// Recording stand-ins for the ContentAPI functions the shared content services answer (content::Services's api_*
// members and varp members): each records one call "ContentAPI.<name>" with the player's oid (or the entity: the
// player's oid, ["npc", oid]) and its arguments, and answers from the case's state as the recording host does
// (oracle/content-kit/hosts.rs): the player's containers (core.game.container.Container's state), the case's
// "equipSlots"/"worn", "skills", "npcShops", the varps and varbits (Oracle.kitVar). Their bodies are
// content-api-oracle's; the live world runs the ported bodies. sendMessage and removeItem(player, Item) are the
// dialogue-dsl adapter's ("apiMessage", "removeItem"); setVarp, setVarbit and getStatLevel are in ContentAPIShared.kt
// (the quest kit's ContentAPI.kt defines them too, and its overlay replaces that file).

private fun who(entity: core.game.node.entity.Entity): Any =
    if (entity is Player) entity.oid else listOf("npc", entity.oid())

private fun box(player: Player, container: Container): core.game.container.Container? = when (container) {
    Container.INVENTORY -> player.inventory
    Container.BANK -> player.bank
    Container.EQUIPMENT -> player.equipment
    Container.BoB -> null
}

private fun animRec(anim: Any?): Any = when (anim) {
    is Int -> listOf(anim, "MID")
    is core.game.world.update.flag.context.Animation -> anim.rec()
    else -> throw IllegalStateException("Invalid value passed for anim")
}

private fun gfxRec(gfx: Any?): Any = when (gfx) {
    is Int -> listOf(gfx, 0, 0)
    is Graphics -> gfx.rec()
    else -> throw IllegalStateException("Invalid parameter passed for graphics.")
}

private fun caseValue(key: String): Any =
    oracle.Oracle.worldValue(key) ?: throw IllegalStateException("the case gives no $key")

// amountInEquipment: the id's EQUIP_SLOT (the case's "equipSlots"; the original reads equipment[-1] for an item
// without one, which fails: so does a missing entry), then that slot's item in the case's "worn".
private fun worn(id: Int): Int {
    val slot = (caseValue("equipSlots") as Map<*, *>)[id.toString()]
        ?: throw IllegalStateException("the case gives no equipSlots.$id")
    val item = (caseValue("worn") as Map<*, *>)[oracle.Rec.n(slot).toString()] as? List<*> ?: return 0
    return if (oracle.Rec.n(item[0]) == id) oracle.Rec.n(item[1]) else 0
}

private fun level(key: String, skill: Int): Int {
    val value = (caseValue(key) as Map<*, *>)[skill.toString()] ?: throw IllegalStateException("the case gives no $key.$skill")
    return oracle.Rec.n(value)
}

fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    oracle.Rec.emit("ContentAPI.addItem", player.oid, id, amount, container.name)
    return box(player, container)?.store(id, amount) ?: false
}

// removeItem(player, item, container). With an Item and the inventory it answers as the dialogue-dsl adapter's
// removeItem(player, Item) does ("removeItem", the case's "remove" flag), so the call records the same whichever
// overload Kotlin binds (a two-argument call with an Item binds the adapter's, an explicit container this one).
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    if (item is core.game.node.item.Item && container == Container.INVENTORY) {
        oracle.Rec.emit("removeItem", player.oid, item.ref)
        return oracle.Oracle.flag("remove")
    }
    val (arg, id, amount) = when (item) {
        is core.game.node.item.Item -> Triple(item.ref, item.id, item.amount)
        is Int -> Triple(item, item, 1)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    oracle.Rec.emit("ContentAPI.removeItem", player.oid, arg, container.name)
    val first = box(player, container) ?: return false
    return first.take(id, amount) || (container == Container.BANK && player.bankSecondary.take(id, amount))
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    oracle.Rec.emit("ContentAPI.addItemOrDrop", player.oid, id, amount)
    val units = if (amount == 1 || core.game.container.Container.stackable(id)) listOf(amount) else List(maxOf(amount, 0)) { 1 }
    for (n in units) player.inventory.store(id, n)
}


// The Dig Site's overlay: replaceSlot(player, slot, item) over Container.getSlot's model (one slot per held id, in
// ascending id order): recorded "ContentAPI.replaceSlot" with the player, the slot and the item's ref; one of the id at
// that slot taken and the item stored (nothing taken for an empty slot); answers null (the replaced item, which the
// Dig Site never reads). Only the inventory without a current item is modelled; anything else fails.
fun replaceSlot(player: Player, slot: Int, item: core.game.node.item.Item, currentItem: core.game.node.item.Item? = null, container: Container = Container.INVENTORY): core.game.node.item.Item? {
    oracle.Rec.emit("ContentAPI.replaceSlot", player.oid, slot, item.ref)
    if (currentItem != null || container != Container.INVENTORY) throw IllegalStateException("replaceSlot is modelled for the inventory only")
    val old = player.inventory.slotId(slot)
    if (old != null) player.inventory.take(old, 1)
    player.inventory.store(item.getId(), item.getAmount())
    return null
}

fun amountInInventory(player: Player, id: Int): Int {
    oracle.Rec.emit("ContentAPI.amountInInventory", player.oid, id)
    return player.inventory.held(id)
}

fun inBank(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.Rec.emit("ContentAPI.inBank", player.oid, id, amount)
    return player.bankPrimary.held(id) + player.bankSecondary.held(id) >= amount
}

fun amountInBank(player: Player, id: Int, includeSecondary: Boolean = true): Int {
    oracle.Rec.emit("ContentAPI.amountInBank", player.oid, id, includeSecondary)
    return player.bankPrimary.held(id) + if (includeSecondary) player.bankSecondary.held(id) else 0
}

fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.Rec.emit("ContentAPI.inEquipment", player.oid, id, amount)
    return worn(id) >= amount
}

fun amountInEquipment(player: Player, id: Int): Int {
    oracle.Rec.emit("ContentAPI.amountInEquipment", player.oid, id)
    return worn(id)
}

fun hasSpaceFor(player: Player, item: core.game.node.item.Item): Boolean {
    oracle.Rec.emit("ContentAPI.hasSpaceFor", player.oid, item.ref)
    return player.inventory.need(item.id, item.amount) <= player.inventory.free()
}

fun sendChat(entity: core.game.node.entity.Entity, message: String, delay: Int = -1) {
    oracle.Rec.emit("ContentAPI.sendChat", who(entity), message, delay)
}

fun <T> animate(entity: core.game.node.entity.Entity, anim: T, forced: Boolean = false) {
    oracle.Rec.emit("ContentAPI.animate", who(entity), animRec(anim), forced)
}

fun <A, G> visualize(entity: core.game.node.entity.Entity, anim: A, gfx: G) {
    oracle.Rec.emit("ContentAPI.visualize", who(entity), animRec(anim), gfxRec(gfx))
}

@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: core.game.node.entity.Entity, attribute: String, default: T): T {
    oracle.Rec.emit("ContentAPI.getAttribute", who(entity), attribute, default)
    return ((entity as Player).rawAttributes()[attribute] as T?) ?: default
}

fun <T> setAttribute(entity: core.game.node.entity.Entity, attribute: String, value: T) {
    // A Kotlin function value (Harold's dice game close callback) is recorded as the harness describes it: "fn".
    oracle.Rec.emit("ContentAPI.setAttribute", who(entity), attribute, if (value is Function<*>) "fn" else value)
    (entity as Player).rawAttributes()[attribute] = value as Any
}

fun removeAttribute(entity: core.game.node.entity.Entity, attribute: String) {
    oracle.Rec.emit("ContentAPI.removeAttribute", who(entity), attribute)
    (entity as Player).rawAttributes().remove(attribute.replace("/save:", ""))
}


fun getVarbit(player: Player, varbitId: Int): Int {
    oracle.Rec.emit("ContentAPI.getVarbit", player.oid, varbitId)
    return oracle.Oracle.kitVar("varbits", varbitId)
}

fun openInterface(player: Player, id: Int) {
    oracle.Rec.emit("ContentAPI.openInterface", player.oid, id)
}

fun closeInterface(player: Player) {
    oracle.Rec.emit("ContentAPI.closeInterface", player.oid)
}

fun rewardXP(player: Player, skill: Int, amount: Double) {
    oracle.Rec.emit("ContentAPI.rewardXP", player.oid, skill, amount)
}

fun getDynLevel(entity: core.game.node.entity.Entity, skill: Int): Int {
    oracle.Rec.emit("ContentAPI.getDynLevel", who(entity), skill)
    return level("skills", skill)
}

fun openNpcShop(player: Player, npc: Int): Boolean {
    oracle.Rec.emit("ContentAPI.openNpcShop", player.oid, npc)
    return (caseValue("npcShops") as List<*>).any { oracle.Rec.n(it) == npc }
}
