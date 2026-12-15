package core.game.system.task;

import core.game.node.Node;

/** Adapter: the Pulse members the classes override; the driver calls pulse(). */
public abstract class Pulse {
    public final int delay;

    public Pulse() {
        this(1);
    }

    public Pulse(int delay) {
        this.delay = delay;
    }

    public Pulse(int delay, Node... checks) {
        this.delay = delay;
    }

    public abstract boolean pulse();
}
