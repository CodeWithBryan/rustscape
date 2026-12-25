package content.global.skill.agility;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: AgilityHandler.walk(player, course, start, end, animation, experience, message), recorded. */
public final class AgilityHandler {
    public static void walk(final Player player, final int courseIndex, final Location start, final Location end, final Animation animation, final double experience, final String message) {
        W.emit("agilityWalk", player.index, courseIndex, W.loc(start), W.loc(end), animation == null ? null : animation.getId(), experience, message);
    }
}
