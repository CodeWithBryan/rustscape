package core.game.node.entity.impl;
import core.game.system.task.Pulse;
// The entity's pulse manager: run, clear and isMovingPulse are recorded (isMovingPulse is the case's "moving").
public final class PulseManager {
    // run(pulse) is pinned: run(pulse, PulseType.STANDARD).
    public void run(Pulse pulse) { run(pulse, PulseType.STANDARD); }
    public boolean run(Pulse pulse, PulseType type) {
        oracle.W.emit("run_pulse", oracle.W.keep(pulse), type.name());
        return true;
    }
    public void clear() { oracle.W.emit("pulse_clear"); }
    public boolean isMovingPulse() {
        oracle.W.emit("moving_pulse");
        return Boolean.TRUE.equals(oracle.W.state.get("moving"));
    }
}
