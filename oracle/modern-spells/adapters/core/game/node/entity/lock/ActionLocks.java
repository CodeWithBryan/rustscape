package core.game.node.entity.lock;
import oracle.W;
/** Adapter: the lock queries and the named lock the sources call, recorded and answered from the case. */
public final class ActionLocks {
    public boolean isTeleportLocked() { W.emit("teleportLocked"); return W.flag("teleportLocked"); }
    public boolean isInteractionLocked() { W.emit("interactionLocked"); return W.flag("interactionLocked"); }
    public boolean isComponentLocked() { W.emit("componentLocked"); return W.flag("componentLocked"); }
    public boolean isLocked(String key) { W.emit("isLocked", key); return W.listed("locks", key); }
    public void lock(String key, int ticks) { W.emit("lockNamed", key, ticks); }
}
