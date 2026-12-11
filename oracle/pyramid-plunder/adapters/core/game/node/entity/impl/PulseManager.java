package core.game.node.entity.impl;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import oracle.W;
/**
 * Adapter: run(pulse) with the STANDARD type, as the original's for an entity without a STRONG pulse: the finished
 * current pulse is forgotten, the running one stopped, the new one started and given to the pulser if it runs. The
 * call is recorded with the pulse's class and delay.
 */
public final class PulseManager {
    private final Player player;
    private Pulse current;
    public PulseManager(Player player) { this.player = player; }
    public void run(Pulse pulse) {
        W.emit("pulseRun", player.index, pulse.getClass().getName(), pulse.getDelay());
        if (current != null && !current.isRunning()) current = null;
        if (current != null) {
            current.stop();
            current = null;
        }
        current = pulse;
        pulse.start();
        if (pulse.isRunning()) W.pulses.add(pulse);
    }
}
