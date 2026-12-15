package core.game.activity;
import core.game.world.map.Location;
/** Adapter: the constructor's name; end() and stop(fade) are recorded (activities-oracle covers their bodies). */
public abstract class CutscenePlugin extends ActivityPlugin {
    public CutscenePlugin(String name) { super(name); }
    public void open() {}
    public void end() { oracle.W.emit("cutsceneEnd", oracle.W.label(this)); }
    public Location getStartLocation() { return getBase(); }
    public void stop(boolean fade) { oracle.W.emit("cutsceneStop", oracle.W.label(this), fade); }
}
