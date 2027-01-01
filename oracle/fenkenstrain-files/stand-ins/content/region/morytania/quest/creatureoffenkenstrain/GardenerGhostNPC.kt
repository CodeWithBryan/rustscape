// Compile-only stand-in for GardenerGhostNPC (GardenerGhostDialogue.kt's casts): the members the dialogue names. The
// kit's NPCs are plain NPCs, so the dialogue's casts of its NPC fail (ClassCastException) before any member is read,
// as they would for any NPC that is not the ghost; the class and its pulses run in the live world only
// (world/live/creature_of_fenkenstrain.rs). A file no other build has (oracle/fenkenstrain-files).
package content.region.morytania.quest.creatureoffenkenstrain

import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.world.map.Location

class GardenerGhostNPC : NPC(-1, 1675) {
    var target: Player?
        get() = throw IllegalStateException("GardenerGhostNPC is compile-only here")
        set(value) = throw IllegalStateException("GardenerGhostNPC is compile-only here")
    val graveLocation: Location
        get() = throw IllegalStateException("GardenerGhostNPC is compile-only here")

    fun startFollowing(player: Player) {
        throw IllegalStateException("GardenerGhostNPC is compile-only here")
    }

    fun continueFollowing(player: Player) {
        throw IllegalStateException("GardenerGhostNPC is compile-only here")
    }
}
