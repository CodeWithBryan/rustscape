package core.game.world;

/** Adapter: GameWorld.getPulser(); this corpus submits no pulse. */
public final class GameWorld {
    public static final class Pulser { public void submit(core.game.system.task.Pulse p) { throw oracle.W.unreached("Pulser.submit"); } }
    public static Pulser getPulser() { throw oracle.W.unreached("GameWorld.getPulser"); }
}
