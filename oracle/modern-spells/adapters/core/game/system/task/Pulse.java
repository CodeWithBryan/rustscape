package core.game.system.task;
/** Adapter: the members the sources call; the delay is kept, a pulse names itself by its class. */
public abstract class Pulse {
    private int delay = 1;
    public Pulse() { }
    public Pulse(int delay, core.game.node.Node... checks) { this.delay = delay; }
    public abstract boolean pulse();
    public boolean update() { return pulse(); }
    public void stop() { oracle.W.emit("stopPulse"); }
    public int getDelay() { return delay; }
    public void setDelay(int delay) { oracle.W.emit("pulseDelay", delay); this.delay = delay; }
    @Override public String toString() { return getClass().getName() + " " + delay; }
}
