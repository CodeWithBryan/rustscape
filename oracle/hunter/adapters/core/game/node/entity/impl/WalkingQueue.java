package core.game.node.entity.impl;
import oracle.W;
/** Adapter: reset is recorded. */
public final class WalkingQueue {
    private final Object owner;
    public WalkingQueue(Object owner) { this.owner = owner; }
    public void reset() { W.emit("walkReset", W.label(owner)); }
}
