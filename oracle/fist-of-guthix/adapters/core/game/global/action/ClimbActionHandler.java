package core.game.global.action;

import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;

/** Adapter: climbLadder records the ladder and the option. */
public final class ClimbActionHandler {
    public static boolean climbLadder(Player player, Scenery startLadder, String option) {
        oracle.W.emit("climbLadder", player.name, startLadder.getId(), oracle.W.loc(startLadder.getLocation()), option);
        return true;
    }
}
