package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the pulser records and keeps submissions; the tick count is the declared `worldTicks`. */
public final class GameWorld {
    public static int getTicks() { return W.number("worldTicks", 0); }
    public static Pulser getPulser() { return new Pulser(); }
    public static final class Pulser {
        public void submit(Pulse pulse) {
            String name = pulse.getClass().getName();
            W.emit("submit", name.substring(name.lastIndexOf('.') + 1), pulse.getDelay());
            oracle.Oracle.pending.add(pulse);
        }
    }
}
