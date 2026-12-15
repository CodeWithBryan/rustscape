package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the climb animations; climb records its arguments. */
public final class ClimbActionHandler {
    public static final Animation CLIMB_UP = new Animation(828);
    public static final Animation CLIMB_DOWN = new Animation(827);
    public static void climb(Player player, Animation animation, Location destination, String... messages) {
        W.emit("climb", animation == null ? null : animation.getId(), W.tile(destination), W.lines(messages));
    }
}
