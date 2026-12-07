package core.game.node.entity.impl;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: run starts the pulse and records whether it would be submitted (what the manager stops is not covered); clear is recorded. */
public final class PulseManager {
    private final Object owner;
    public PulseManager(Object owner) { this.owner = owner; }
    public void run(Pulse pulse) {
        W.emit("run", W.label(owner));
        W.pulse = pulse;
        pulse.start();
        if (pulse.isRunning()) W.emit("submit");
    }
    public void clear() { W.emit("clearPulses", W.label(owner)); }
}
