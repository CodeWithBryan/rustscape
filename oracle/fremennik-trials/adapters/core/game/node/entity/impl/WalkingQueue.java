package core.game.node.entity.impl;

import java.util.ArrayDeque;
import oracle.W;

/** Adapter: the walking queue's steps, whose clear is recorded. Not a port. */
public class WalkingQueue {
    private final ArrayDeque<Object> queue;
    public WalkingQueue(core.game.node.entity.Entity owner) {
        queue = new ArrayDeque<Object>() {
            @Override public void clear() { W.emit("walkClear", W.name(owner)); super.clear(); }
        };
    }
    public ArrayDeque<Object> getQueue() { return queue; }
}
