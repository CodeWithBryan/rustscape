package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the door calls recorded (guild-doors' corpus covers them). */
public final class DoorActionHandler {
    public static void handleAutowalkDoorWithLocation(Player player, Scenery door, Location end) {
        W.emit("autowalkWithLocation", door.getId(), end.getX(), end.getY(), end.getZ());
    }
    public static Location getDestination(Player player, Scenery door) {
        W.emit("doorDestination", door.getId());
        return null;
    }
}
