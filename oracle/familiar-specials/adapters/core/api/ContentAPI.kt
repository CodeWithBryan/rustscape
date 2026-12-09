package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import oracle.W

// The ContentAPI functions the classes import (the Java classes through ContentAPIKt, the Kotlin classes as top-level
// functions). Each records one event named after the native specials::Host method and answers from the case.
fun playAudio(player: Player, sound: Int) { W.emit("play_audio", player.key, sound) }
fun applyPoison(entity: Entity, source: Entity, severity: Int) { W.emit("apply_poison", entity.key, source.key, severity) }
fun curePoison(entity: Entity) { W.emit("cure_poison", entity.key) }
fun removeTimer(entity: Entity, identifier: String) { W.emit("remove_timer", entity.key, identifier) }
fun isPoisoned(entity: Entity): Boolean { W.emit("is_poisoned", entity.key); return W.flag("poisoned") }
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    W.emit("bank_add", player.key, id, amount)
    return !W.flag("bankAddFails")
}
// removeItem(player, item, container): false for the containers the case lists in "apiRemoveFails".
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    val it = item as core.game.node.item.Item
    W.emit("container_remove", player.key, container.name, it.id, it.amount)
    val v = W.state.get("apiRemoveFails") ?: return true
    return !(v as org.json.simple.JSONArray).contains(container.name)
}
// amountInInventory(player, id): the original's body (player.inventory.getAmount(id)).
fun amountInInventory(player: Player, id: Int): Int {
    return player.inventory.getAmount(id)
}
fun stun(entity: Entity, ticks: Int) { W.emit("stun", entity.key, ticks) }
