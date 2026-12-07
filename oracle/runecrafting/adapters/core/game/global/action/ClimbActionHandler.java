package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: records the climb. */
public final class ClimbActionHandler {
    public static boolean climb(Player player, Object animation, Location destination) {
        W.emit("climb", animation == null ? null : "animation", destination.json());
        return true;
    }
}
