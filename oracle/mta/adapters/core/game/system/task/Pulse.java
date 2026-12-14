package core.game.system.task;
import core.game.node.Node;
import oracle.W;
/** Adapter: a pulse's running flag and delay; its calls recorded by class name. */
public abstract class Pulse {
    private boolean running; private int delay;
    public Pulse(int delay, Node... checks) { this.delay = delay; }
    public Pulse() { this(1); }
    public abstract boolean pulse();
    public void stop() { W.emit("stop", tag()); running = false; }
    public void start() { W.emit("start", tag()); running = true; }
    public void restart() { W.emit("restart", tag()); }
    public boolean isRunning() { W.emit("isRunning", tag()); return running; }
    public void setDelay(int delay) { W.emit("setDelay", tag(), delay); this.delay = delay; }
    public int getDelay() { return delay; }
    public String tag() { return getClass().getName(); }
}
