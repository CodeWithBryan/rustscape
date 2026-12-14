package core.game.world;

import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: the declared tick count; the pulser keeps and records a submission; no settings (not dev mode). */
public final class GameWorld {
    public static final class PulseRunner {
        public void submit(Pulse pulse) {
            W.emit("submit", pulse.getClass().getName(), pulse.delay);
            W.pulses.add(pulse);
        }
    }
    public static final class Settings {
        public boolean isDevMode() { return false; }
    }
    public static int ticks;
    public static final PulseRunner Pulser = new PulseRunner();
    public static Settings settings;
}
