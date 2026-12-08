package core.game.system.task;
/** Adapter: the pulse's delay field and body; the driver calls pulse() itself. */
public abstract class Pulse {
    private int delay;
    public Pulse() { this(1); }
    public Pulse(int delay) { this.delay = delay; }
    public int getDelay() { return delay; }
    public void setDelay(int delay) { this.delay = delay; }
    public abstract boolean pulse();
}
