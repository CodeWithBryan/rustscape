package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the declared tick, the dev-mode setting and the world pulser (GameWorld.Pulser, getPulser()). */
public final class GameWorld {
    public static final PulseRunner Pulser = new PulseRunner();
    public static int getTicks() { return W.number("ticks"); }
    public static Settings getSettings() { return new Settings(); }
    public static PulseRunner getPulser() { return Pulser; }
    public static final class Settings {
        public boolean isDevMode() { W.emit("devMode"); return W.flag("dev"); }
    }
    public static final class PulseRunner {
        public void submit(Pulse pulse) { W.emit("submitWorld"); W.world.add(pulse); }
    }
}
