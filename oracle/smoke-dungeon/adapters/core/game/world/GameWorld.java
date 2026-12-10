package core.game.world;

import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: the declared tick count; the pulser records the submission. */
public final class GameWorld {
    public static final class Pulser {
        public void submit(Pulse pulse) { W.emit("submit"); }
    }
    private static final Pulser PULSER = new Pulser();
    public static int getTicks() { return W.ticks; }
    public static Pulser getPulser() { return PULSER; }
}
