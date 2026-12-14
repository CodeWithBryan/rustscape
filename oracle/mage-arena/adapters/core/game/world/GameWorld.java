package core.game.world;

import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: the pulser keeps and records a submission; the settings' name is the case's "serverName". */
public final class GameWorld {
    public static final class PulseRunner {
        public void submit(Pulse pulse) {
            W.emit("submit", pulse.getClass().getName(), pulse.delay);
            W.pulses.add(pulse);
        }
    }
    public static final class Settings {
        public String getName() { return (String) W.state.get("serverName"); }
    }
    private static final PulseRunner PULSER = new PulseRunner();
    public static PulseRunner getPulser() { return PULSER; }
    public static Settings getSettings() { return new Settings(); }
}
