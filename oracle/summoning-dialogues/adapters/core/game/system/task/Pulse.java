package core.game.system.task;
/** The pulse a body submits: its delay; the driver runs pulse(). */
public abstract class Pulse {
    private final int delay;
    public Pulse(int delay, core.game.node.Node... checks) { this.delay = delay; }
    public int getDelay() { return delay; }
    public abstract boolean pulse();
}
