package content.global.skill.agility;

import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;

/** Adapter: the walk records itself. */
public final class AgilityHandler {
    public static void walk(Player player, int course, Location start, Location end, Animation animation, double xp, String message) {
        W.emit("agilityWalk", player.name, course, W.loc(start), W.loc(end), animation.getId(), W.bits(xp), message);
    }
}
