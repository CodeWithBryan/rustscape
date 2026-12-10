package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the two climbs are recorded; ClimbActionHandler itself is world::global_handlers::climb. */
public final class ClimbActionHandler {
    public static void climb(final Player player, Animation animation, final Location destination, final String... messages) {
        W.emit("climb", animation == null ? null : animation.getId(), W.tile(destination), messages.length);
    }
    public static boolean climbLadder(Player player, Scenery startLadder, String option) {
        W.emit("climbLadder", startLadder.getId(), option);
        return true;
    }
}
