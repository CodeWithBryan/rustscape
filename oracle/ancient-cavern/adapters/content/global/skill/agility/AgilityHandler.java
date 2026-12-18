package content.global.skill.agility;

import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;

/** Adapter: forceWalk is recorded (its movement is the agility port's). */
public final class AgilityHandler {
    public static Object forceWalk(Player player, int courseIndex, Location start, Location end, Animation animation, int speed, double experience, String message) {
        W.emit("force_walk", player.name, courseIndex, W.loc(start), W.loc(end), animation.getId(), speed, experience, message);
        return null;
    }

    private AgilityHandler() {}
}
