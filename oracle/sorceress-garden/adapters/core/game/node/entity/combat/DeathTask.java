package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: isDead(entity), recorded and answered from the player's declared "dead". */
public final class DeathTask {
    public static boolean isDead(Entity e) {
        int p = ((Player) e).index;
        W.emit("isDead", p);
        return Boolean.TRUE.equals(W.player(p).get("dead"));
    }
}
