package core.game.node.entity.combat;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: isProjectileClipped(entity, victim, checkClose), recorded and answered from the player's declared "clipped" (true without one). */
public abstract class CombatSwingHandler {
    public static boolean isProjectileClipped(Entity entity, Node victim, boolean checkClose) {
        int p = ((Player) victim).index;
        W.emit("projectileClipped", entity.who(), p, checkClose);
        return !Boolean.FALSE.equals(W.player(p).get("clipped"));
    }
}
