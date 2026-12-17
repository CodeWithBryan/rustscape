package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the world pulser records what is submitted and keeps it for the driver. */
public final class GameWorld {
    public static final class Pulser {
        /** Static, so Kotlin's GameWorld.Pulser.submit(pulse) reaches it too. */
        public static void submit(Pulse pulse) {
            W.pulses.add(pulse);
            Object check;
            try {
                check = pulse.getNodeCheck(0);
            } catch (NullPointerException e) {
                check = null;
            }
            W.emit("submit", pulse.getDelay(), check instanceof core.game.node.entity.npc.NPC ? ((core.game.node.entity.npc.NPC) check).index : -1);
        }
    }
    /** GameWorld.getTicks(): the case's "ticks". */
    public static int getTicks() { return W.ticks(); }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
}
