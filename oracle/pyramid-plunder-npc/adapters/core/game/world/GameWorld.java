package core.game.world;

/** Adapter: the clock is the case's "ticks". */
public final class GameWorld {
    public static int getTicks() {
        return oracle.W.num(oracle.W.state.get("ticks"));
    }

    private GameWorld() {}
}
