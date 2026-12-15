package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the climbs, recorded (ClimbActionHandler's own bodies are global-handlers-oracle's). */
public final class ClimbActionHandler {
    public static final Animation CLIMB_UP = new Animation(828);
    public static final Animation CLIMB_DOWN = new Animation(827);
    public static boolean climbLadder(Player player, Scenery startLadder, String option) {
        W.emit("climbLadder", startLadder.getId(), W.tile(startLadder.getLocation()), option);
        return true;
    }
    public static void climb(final Player player, Animation animation, final Location destination, final String... messages) {
        W.emit("climb", animation == null ? null : animation.getId(), W.tile(destination), W.lines(messages));
    }
}
