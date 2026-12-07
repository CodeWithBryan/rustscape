package core.game.node.entity.combat;
import core.game.node.Node;
import oracle.W;
/** Adapter: EXPERIENCE_MOD (unread here) and isProjectileClipped, recorded and answered by the case ("clipped"). */
public abstract class CombatSwingHandler {
    public static double EXPERIENCE_MOD = 4.0;
    public static boolean isProjectileClipped(Node entity, Node victim, boolean checkClose) {
        W.emit("projectileClipped", victim.getId(), checkClose);
        return W.state.get("clipped") == null || W.flag("clipped");
    }
}
