package core.game.world;

import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: the pulser's submit is recorded (the pulse's class and delay) and the pulse kept for the driver. */
public final class GameWorld {
    public static Pulser getPulser() {
        return new Pulser();
    }

    public static final class Pulser {
        public void submit(Pulse pulse) {
            W.emit("submit", pulse.getClass().getName(), pulse.getDelay(), W.keep(pulse));
        }
    }

    private GameWorld() {}
}
