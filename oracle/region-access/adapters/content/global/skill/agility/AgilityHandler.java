package content.global.skill.agility;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: AgilityHandler.walk, recorded with its arguments (its body is world::agility's, checked by the agility corpus). */
public final class AgilityHandler {
    public static void walk(Player player, int courseIndex, Location start, Location end, Animation animation, double experience, String message) {
        W.emit("agilityWalk", courseIndex, W.tile(start), W.tile(end), animation == null ? null : animation.getId(), experience, message);
    }
    /** The infiniteRun overload (the seven-argument one is its false), recorded apart. */
    public static void walk(Player player, int courseIndex, Location start, Location end, Animation animation, double experience, String message, boolean infiniteRun) {
        W.emit("agilityWalkRun", courseIndex, W.tile(start), W.tile(end), animation == null ? null : animation.getId(), experience, message, infiniteRun);
    }
}
