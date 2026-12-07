package core.game.node.entity.combat;
import oracle.W;
/** Adapter: an entity's declared death state, recorded. */
public final class DeathTask {
    public static boolean isDead(core.game.node.entity.Entity e) { W.emit("isDead", W.label(e)); return W.npcFlag(e, "dead"); }
}
