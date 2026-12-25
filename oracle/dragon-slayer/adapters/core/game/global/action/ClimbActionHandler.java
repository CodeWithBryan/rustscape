package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: ClimbActionHandler.climb and climbLadder, recorded (the climbs are ladders' own corpus; climbLadder answers true). */
public final class ClimbActionHandler {
    public static void climb(final Player player, Animation animation, final Location destination, final String... messages) {
        W.emit("climb", player.index, animation.getId(), W.loc(destination), messages.length);
    }
    public static boolean climbLadder(Player player, Scenery startLadder, String option) {
        W.emit("climbLadder", player.index, startLadder.who(), option);
        return true;
    }
}
