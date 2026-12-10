package core.game.system.task;

/** Adapter: a pulse's delay (the driver runs pulse() as the pulser would; its counting is not covered here). */
public abstract class Pulse {
    public final int delay;
    public Pulse() { this(1); }
    public Pulse(int delay) { this.delay = delay; }
    public abstract boolean pulse();
}
