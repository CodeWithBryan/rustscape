package core.game.system.task;
import core.game.node.Node;
/** Adapter: a pulse's delay and body. */
public abstract class Pulse {
    private int delay;
    public Pulse(int delay, Node... checks) { this.delay = delay; }
    public int getDelay() { return delay; }
    public void setDelay(int delay) { this.delay = delay; }
    public abstract boolean pulse();
}
