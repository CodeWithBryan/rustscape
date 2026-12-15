package core.game.node.entity.impl;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: run records the pulse and keeps it for the driver. */
public final class PulseManager {
    public void run(Pulse pulse) { W.pulses.add(pulse); W.emit("run"); }
}
