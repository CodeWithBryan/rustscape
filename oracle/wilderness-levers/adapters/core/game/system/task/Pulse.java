package core.game.system.task;
import core.game.node.Node;
/** Adapter: the delay and the nodes; the driver runs pulse(). */
public abstract class Pulse {
    private final int delay;
    public Pulse() { this(1); }
    public Pulse(int delay, Node... checks) { this.delay = delay; }
    public int getDelay() { return delay; }
    public abstract boolean pulse();
}
