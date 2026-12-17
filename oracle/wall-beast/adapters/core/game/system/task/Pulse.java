package core.game.system.task;

/** A pulse the pulse manager may hold; its stop is recorded. */
public class Pulse {
    public final String owner;
    public Pulse(String owner) { this.owner = owner; }
    public void stop() { oracle.W.emit("pulseStop", owner, getClass().getSimpleName()); }
}
