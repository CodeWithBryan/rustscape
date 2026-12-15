package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
/** Adapter: both climbs are recorded (the summoning corpus covers the handler). */
public final class ClimbActionHandler {
    public static boolean climbLadder(Player player, Scenery ladder, String option) { oracle.W.emit("climbLadder", ladder.getId(), option); return true; }
    public static void climb(Player player, Animation animation, Location destination, String... messages) {
        oracle.W.emit("climb", animation.getId(), destination.getX(), destination.getY(), destination.getZ(), messages.length);
    }
}
