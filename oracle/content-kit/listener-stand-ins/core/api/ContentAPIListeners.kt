// ContentAPI members listener content calls beyond the dialogue-dsl adapter and the kit's ContentAPIContent.kt:
// recording stand-ins (top-level functions of package core.api, with the original signatures). Each records one call;
// the native port answers it with content::listener::ListenerHost.
package core.api

import core.game.node.scenery.Scenery
import core.game.world.map.Location
import oracle.Rec

/** `replaceScenery(toReplace, with, forTicks, loc)`: recorded with the scenery's oid and the location (null: none). */
fun replaceScenery(toReplace: Scenery, with: Int, forTicks: Int, loc: Location? = null) {
    Rec.emit("replaceScenery", toReplace.oid, with, forTicks, if (loc == null) null else listOf(loc.x, loc.y, loc.z))
}
