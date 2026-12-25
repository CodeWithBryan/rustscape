package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: DeathTask.isDead(entity), recorded and answered from the case's "dead". */
public final class DeathTask {
    public static boolean isDead(Entity e) { W.emit("isDead", e.who()); return Boolean.TRUE.equals(W.state.get("dead")); }
}
