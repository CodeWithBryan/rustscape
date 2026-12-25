package core.game.system.task;

/** Adapter: a pulse with its delay (1 for Pulse()); the driver runs pulse() when a case asks. Not a port. */
public abstract class Pulse {
    private final int delay;
    public Pulse() { this(1); }
    public Pulse(int delay) { this.delay = delay; }
    public int getDelay() { return delay; }
    public abstract boolean pulse();
}
