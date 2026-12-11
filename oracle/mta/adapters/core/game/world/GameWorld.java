package core.game.world;
import core.game.system.task.Pulse;
import oracle.W;
import java.util.ArrayList;
import java.util.List;
/** Adapter: the pulser keeps what is submitted (the driver runs it); the settings answer the case's devMode. */
public final class GameWorld {
    public static final List<Pulse> SUBMITTED = new ArrayList<>();
    public static final class Pulser { public void submit(Pulse p) { W.emit("submit", p.tag()); SUBMITTED.add(p); } }
    public static final class Settings { public boolean isDevMode() { return W.flag(W.state, "devMode"); } }
    private static final Pulser PULSER = new Pulser();
    public static Pulser getPulser() { return PULSER; }
    public static Settings getSettings() { return new Settings(); }
}
