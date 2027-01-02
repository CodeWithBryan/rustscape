// Recording stand-in for LightCreatureBehavior (TearsOfGuthixListeners.crossTheChasm): moveLightCreature is
// recorded "LightCreatureBehavior.moveLightCreature" with the NPC's oid and the location, never run (its walk is
// aesthetics). Not a port of the behaviour. A file no other build has (oracle/tears-of-guthix-files).
package content.region.misthalin.lumbridge.quest.tearsofguthix

import core.game.node.entity.npc.NPC
import core.game.world.map.Location

class LightCreatureBehavior {
    companion object {
        fun moveLightCreature(self: NPC, location: Location) {
            oracle.Rec.emit("LightCreatureBehavior.moveLightCreature", self.oid(), location.x, location.y, location.z)
        }
    }
}
