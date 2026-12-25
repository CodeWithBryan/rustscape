package core.game.global.action;

import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;

/** Adapter: ClimbActionHandler.climb, recorded (its walk and teleport are the climb handler's port). Not a port. */
public final class ClimbActionHandler {
    public static void climb(Player player, Animation animation, Location destination) {
        W.emit("climb", animation.getId(), W.loc(destination));
    }
}
