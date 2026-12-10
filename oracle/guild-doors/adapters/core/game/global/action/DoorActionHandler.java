package core.game.global.action;
import core.game.node.entity.Entity;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the door side and the autowalk with an end location are recorded; their answers come from the case. */
public final class DoorActionHandler {
    public static Location getDestination(Entity entity, Scenery door) { W.emit("doorDestination", door.getId()); return W.location("destination"); }
    public static boolean handleAutowalkDoorWithLocation(final Entity entity, final Scenery object, final Location endLocation) {
        W.emit("autowalkWith", object.getId(), W.tile(endLocation));
        return true;
    }
}
