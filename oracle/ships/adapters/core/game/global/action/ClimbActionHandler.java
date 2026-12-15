package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the climb recorded. */
public final class ClimbActionHandler {
    public static void climb(Player player, Animation animation, Location destination, String... messages) {
        W.emit("climb", animation == null ? null : animation.getId(), destination.getX(), destination.getY(), destination.getZ());
    }
}
