package core.game.node.entity.impl;

import oracle.W;

/** Adapter: the original Priority constants (pinned text); stop() is recorded. */
public class Animator {
    /* PRIORITY */
    private final String owner;

    public Animator(String owner) {
        this.owner = owner;
    }

    public void stop() {
        W.emit("animator_stop", owner);
    }
}
