// Stand-in for a player's Patch (content/global/skill/farming/Patch.kt) as FarmingPatch.getPatchFor answers it: the
// members GardenerDialoguePlugin reads, each recorded with the patch's name and answered from the case's "patches"
// entry of that name ({"plantable": bool, "grown": bool}; absent: neither): `plantable` ("Patch.plantable": a kit
// Plantable when "plantable" is true, otherwise null), isGrown() ("Patch.isGrown") and clear() ("Patch.clear").
// `patch` is the FarmingPatch itself (a constructor value, not recorded). Not a port of Patch.
package content.global.skill.farming

import core.game.node.entity.player.Player

class Patch(val player: Player, val patch: FarmingPatch) {
    private fun state(key: String): Boolean {
        val entry = oracle.Oracle.mapValue("patches", patch.name) as? Map<*, *> ?: return false
        return entry[key] == true
    }

    val plantable: Plantable?
        get() {
            oracle.Rec.emit("Patch.plantable", patch.name)
            return if (state("plantable")) Plantable.STAND_IN else null
        }

    fun isGrown(): Boolean {
        oracle.Rec.emit("Patch.isGrown", patch.name)
        return state("grown")
    }

    fun clear() {
        oracle.Rec.emit("Patch.clear", patch.name)
    }
}
