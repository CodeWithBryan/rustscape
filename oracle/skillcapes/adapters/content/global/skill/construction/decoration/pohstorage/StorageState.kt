package content.global.skill.construction.decoration.pohstorage

import core.game.node.entity.player.Player
import oracle.W
import org.json.simple.JSONArray

/** Adapter: the one rack trim reads, its ids (an insertion-ordered set) the case's declared "rack". */
class StorageState(val player: Player) {
    fun getContainer(type: StorableFamily): StorageContainer = StorageContainer()
}

class StorageContainer {
    @Suppress("UNCHECKED_CAST")
    private val stored: JSONArray get() = W.state["rack"] as JSONArray
    fun getItems(): List<Int> {
        W.emit("rackItems")
        return stored.map { (it as Number).toInt() }
    }
    fun withdraw(id: Int): Boolean {
        W.emit("rackWithdraw", id)
        return stored.remove(id.toLong())
    }
    @Suppress("UNCHECKED_CAST")
    fun addItem(id: Int) {
        W.emit("rackAdd", id)
        // A LinkedHashSet: an id already stored stays where it is.
        if (!stored.contains(id.toLong())) stored.add(id.toLong())
    }
}
