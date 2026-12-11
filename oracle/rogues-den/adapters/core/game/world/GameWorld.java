package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: a pulser that keeps the submitted pulses, in order, for the driver's ticks. */
public final class GameWorld {
    public static final class Pulser {
        public void submit(Pulse pulse) { W.emit("submit", pulse.getDelay()); W.pulses.add(pulse); }
    }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
}
