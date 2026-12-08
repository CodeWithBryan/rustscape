package core.game.world;
import core.game.system.task.Pulse;
/** Compile-only adapter for SummoningTrainingRoom's FluffyCutscene and FluffyDialogue, which no case runs: every member throws. */
public final class GameWorld {
    public static final class Pulser { public void submit(Pulse pulse) { throw new UnsupportedOperationException("not modelled"); } }
    public static Pulser getPulser() { throw new UnsupportedOperationException("not modelled"); }
}
