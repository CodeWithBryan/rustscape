package content.global.skill.farming

import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import oracle.W

/** Adapter: the compost bins the lunar spells look up, answered by the case ("compostBin", "compostBinId"). */
class CompostBins {
    companion object {
        @JvmStatic fun forObject(obj: Scenery): CompostBins? { W.emit("compostBin"); return if (W.flag("compostBin")) CompostBins() else null }
        @JvmStatic fun forObjectID(id: Int): CompostBins? { W.emit("compostBinId", id); return if (W.flag("compostBin")) CompostBins() else null }
    }
}

enum class CompostType { NONE, COMPOST, SUPERCOMPOST }

/** Adapter: a farming patch of the case ("farmingPatch"); its player's patch is recorded ("patchFor"). */
class FarmingPatch {
    fun getPatchFor(player: Player, addPatch: Boolean = true): Patch { W.emit("patchFor"); return Patch() }
    companion object {
        @JvmStatic fun forObject(obj: Scenery): FarmingPatch? { W.emit("farmingPatch"); return if (W.flag("farmingPatch")) FarmingPatch() else null }
    }
}

/** Adapter: each read is recorded ("patch", the member) and answered by the case's "patch" list. */
class Patch {
    private fun q(name: String): Boolean { W.emit("patch", name); return W.listed("patch", name) }
    var isDiseased: Boolean
        get() = q("isDiseased")
        set(value) { throw IllegalStateException("not covered") }
    var isDead: Boolean
        get() = q("isDead")
        set(value) { throw IllegalStateException("not covered") }
    var compost: CompostType
        get() = throw IllegalStateException("not covered")
        set(value) { W.emit("compost", value.name) }
    fun isWeedy(): Boolean = q("isWeedy")
    fun isEmptyAndWeeded(): Boolean = q("isEmptyAndWeeded")
    fun isGrown(): Boolean = q("isGrown")
    fun isFertilized(): Boolean = q("isFertilized")
    fun cureDisease() { W.emit("cureDisease") }
}
