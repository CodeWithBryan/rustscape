package oracle;

import core.game.system.task.Pulse;

/** Adapter: an entity's pulse manager (clear and run recorded; run keeps the pulse for the driver). */
public final class PulseManager {
    private final String name;

    public PulseManager(String name) {
        this.name = name;
    }

    public void clear() {
        W.emit("clearPulses", name);
    }

    public void run(Pulse pulse) {
        W.emit("submitPulse", name, W.nextPulse);
        W.pulses.put(W.nextPulse, new Object[] {name, pulse});
    }
}
