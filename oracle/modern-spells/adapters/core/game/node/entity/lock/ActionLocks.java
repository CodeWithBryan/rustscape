package core.game.node.entity.lock;
import oracle.W;
/** Adapter: the lock queries and the named lock the sources call, recorded and answered from the entity's state. */
public final class ActionLocks {
    private final Object owner;
    public ActionLocks() { this(null); }
    public ActionLocks(Object owner) { this.owner = owner; }
    public boolean isTeleportLocked() { W.emitAs(owner, "teleportLocked"); return W.flagOf(owner, "teleportLocked"); }
    public boolean isInteractionLocked() { W.emitAs(owner, "interactionLocked"); return W.flagOf(owner, "interactionLocked"); }
    public boolean isComponentLocked() { W.emit("componentLocked"); return W.flag("componentLocked"); }
    public boolean isLocked(String key) { W.emit("isLocked", key); return W.listed("locks", key); }
    public void lock(String key, int ticks) { W.emit("lockNamed", key, ticks); }
}
