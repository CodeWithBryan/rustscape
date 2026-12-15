package core.game.node.entity.lock;
import oracle.W;
/** Adapter: the interaction and movement locks from the case's state. */
public final class ActionLocks {
    public boolean isInteractionLocked() { W.emit("isInteractionLocked"); return W.flag("interactionLocked"); }
    public boolean isMovementLocked() { W.emit("isMovementLocked"); return W.flag("movementLocked"); }
}
