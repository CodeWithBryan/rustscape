package core.game.node.entity.impl;

import oracle.W;

/** Adapter: the original Priority constants (pinned text); reset() is recorded. */
public class Animator {
    /* PRIORITY */
    private final String owner;

    public Animator(String owner) {
        this.owner = owner;
    }

    public void reset() {
        W.emit("animator_reset", owner);
    }
}
