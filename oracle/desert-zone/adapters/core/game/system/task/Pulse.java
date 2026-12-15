package core.game.system.task;

import oracle.W;

/** Adapter: the running flag of Pulse (its counting is the pulser's, not covered here). */
public abstract class Pulse {
    private boolean running;
    public Pulse(int delay) { }
    public abstract boolean pulse();
    public boolean isRunning() { return running; }
    public void restart() { W.emit("restart"); }
    public void start() { W.emit("start"); running = true; }
    public void stop() { W.emit("stop"); running = false; }
    /** The driver's reset to a fresh class load. */
    public void reset() { running = false; }
}
