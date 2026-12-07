package core.game.world.map
// A region of the case: isActive is the case's "active", assemblePlayerList(z) the case's player when its "planes" lists z.
class Region(val id: Int) {
    fun isActive(): Boolean {
        oracle.W.emit("region_active", id)
        return oracle.W.state["active"] == true
    }
    fun assemblePlayerList(z: Int): List<core.game.node.entity.player.Player> {
        oracle.W.emit("region_players", id, z)
        val planes = oracle.W.state["planes"] as? org.json.simple.JSONArray ?: return listOf()
        return if (planes.any { (it as Number).toInt() == z }) listOf(oracle.W.player) else listOf()
    }
}
