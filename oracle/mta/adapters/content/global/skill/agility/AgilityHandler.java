package content.global.skill.agility;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
public final class AgilityHandler {
    public static Object walk(Player p, int delay, Location start, Location end, Animation anim, double exp, String message) {
        W.emit("agilityWalk", p.getName(), delay, W.list(start.getX(), start.getY(), start.getZ()), W.list(end.getX(), end.getY(), end.getZ()), anim.id, exp, message);
        return null;
    }
}
