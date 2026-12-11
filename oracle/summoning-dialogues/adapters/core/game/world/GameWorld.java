package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** getPulser().submit(pulse) is recorded and the pulse kept for the driver's "pulse" operation; getTicks is declared. */
public final class GameWorld {
    public static final class Pulser {
        public void submit(Pulse pulse) { W.emit("submit", pulse.getDelay()); W.pulses.add(pulse); }
    }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
    public static int getTicks() { return W.ticks; }
}
