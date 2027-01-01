package core.game.world;
import core.game.system.task.Pulse;
/** Adapter: the pulser records each submitted pulse (its class, delay and node checks) and keeps it for the driver;
 * getTicks answers the case's "ticks". */
public final class GameWorld {
    public static final class Pulser { public void submit(Pulse pulse) { oracle.W.submit(pulse); } }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
    public static int getTicks() { return oracle.W.number("ticks"); }
}
