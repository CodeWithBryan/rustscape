package core.game.system.task;

import core.game.node.Node;

/** Adapter: a pulse (run by the oracle's ticks); start does nothing. */
public abstract class Pulse {
    public Pulse() { }
    public Pulse(int delay, Node... checks) { }
    public abstract boolean pulse();
    public void start() { }
}
