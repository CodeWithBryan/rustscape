package core.game.activity;
import core.game.world.map.Location;
/** Adapter: stop(fade) is recorded; the rest compiles only (it throws). */
public abstract class CutscenePlugin extends ActivityPlugin {
    public CutscenePlugin(String name) { super(name); }
    public void open() { throw new UnsupportedOperationException("not modelled"); }
    public void end() { throw new UnsupportedOperationException("not modelled"); }
    public Location getStartLocation() { throw new UnsupportedOperationException("not modelled"); }
    public void stop(boolean fade) { oracle.W.emit("cutsceneStop", fade); }
}
