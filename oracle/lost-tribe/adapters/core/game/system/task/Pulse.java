package core.game.system.task;

/** Adapter: a pulse's delay (the driver runs pulse()). Not a port. */
public abstract class Pulse {
    private int delay;
    public Pulse() { this(1); }
    public Pulse(int delay) { this.delay = delay; }
    public Pulse(int delay, Object... checks) { this(delay); }
    public abstract boolean pulse();
    public int getDelay() { return delay; }
    public void setDelay(int d) { delay = d; }
}
