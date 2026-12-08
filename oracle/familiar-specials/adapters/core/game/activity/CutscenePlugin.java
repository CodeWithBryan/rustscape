package core.game.activity;
import core.game.world.map.Location;
import oracle.W;
public class CutscenePlugin {
    public Location getBase() { return new Location(0, 0, 0); }
    public void stop(boolean fade) { W.emit("cutscene_stop", fade); }
}
