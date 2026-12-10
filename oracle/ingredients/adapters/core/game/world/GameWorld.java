package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the declared tick count and a pulser whose submit records the pulse and keeps it for the driver. */
public final class GameWorld {
    public static final class Pulser {
        public void submit(Pulse pulse) { W.submit(pulse); }
    }
    private static final Pulser PULSER = new Pulser();
    public static int getTicks() { W.emit("ticks"); return W.number("ticks"); }
    public static Pulser getPulser() { return PULSER; }
}
