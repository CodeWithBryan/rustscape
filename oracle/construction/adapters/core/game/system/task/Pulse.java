package core.game.system.task;

/** Adapter: a pulse's delay; the pulser is not part of this corpus. */
public abstract class Pulse {
    public Pulse() {}
    public Pulse(int delay, core.game.node.Node... checks) {}
    public abstract boolean pulse();
}
