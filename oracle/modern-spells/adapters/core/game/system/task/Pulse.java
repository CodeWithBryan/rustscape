package core.game.system.task;
/** Adapter: the members the sources call. */
public abstract class Pulse {
    public abstract boolean pulse();
    public boolean update() { return pulse(); }
    public void stop() { oracle.W.emit("stopPulse"); }
}
