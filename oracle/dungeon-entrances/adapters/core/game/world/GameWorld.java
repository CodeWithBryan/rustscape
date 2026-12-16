package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the world pulser records the submit and runs the pulse's first cycle at once (its delay recorded). */
public final class GameWorld {
    public static final class PulseRunner {
        public void submit(Pulse pulse) {
            W.emit("submit", pulse.delay);
            W.emit("pulsed", pulse.pulse());
        }
    }
    private static final PulseRunner PULSER = new PulseRunner();
    public static PulseRunner getPulser() { return PULSER; }
}
