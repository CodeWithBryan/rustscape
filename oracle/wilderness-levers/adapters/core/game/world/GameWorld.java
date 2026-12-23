package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the pulser records the submit and keeps the pulse for the driver's "pulse" operation. */
public final class GameWorld {
    public static final class Pulser {
        public void submit(Pulse pulse) {
            W.emit("submit", pulse.getDelay());
            W.pulses.add(pulse);
        }
    }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
}
