package core.game.world;

import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: the ticks, the pulser (submit records the pulse's class and queues it) and the bot flags. */
public final class GameWorld {
    public static final class Pulser {
        public void submit(Pulse pulse) {
            String name = pulse.getClass().getName();
            W.emit("submit", name.substring(name.lastIndexOf('.') + 1));
            W.pulses.add(pulse);
        }
    }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
    public static int getTicks() { return W.ticks; }
    public static boolean getPCnBotsSpawned() { return W.noviceBots; }
    public static boolean getPCiBotsSpawned() { return W.intermediateBots; }
    public static void setPCnBotsSpawned(boolean v) { W.emit("setBotsSpawned", true, v); W.noviceBots = v; }
    public static void setPCiBotsSpawned(boolean v) { W.emit("setBotsSpawned", false, v); W.intermediateBots = v; }
}
