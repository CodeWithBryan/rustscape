package core.game.world.map.build;

import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.map.Region;
import core.game.world.map.zone.ZoneBorders;
import java.util.List;

/** Adapter: the instance members HouseManager names; this corpus builds no instance. */
public class DynamicRegion extends Region {
    public DynamicRegion(int id, int x, int y) { super(id); throw oracle.W.unreached("new DynamicRegion"); }
    public static ZoneBorders reserveArea(int w, int h) { throw oracle.W.unreached("DynamicRegion.reserveArea"); }
    public void setBorders(ZoneBorders borders) { throw oracle.W.unreached("DynamicRegion.setBorders"); }
    public void setBuild(boolean build) { throw oracle.W.unreached("DynamicRegion.setBuild"); }
    public boolean flagActive() { throw oracle.W.unreached("DynamicRegion.flagActive"); }
    public boolean isActive() { throw oracle.W.unreached("DynamicRegion.isActive"); }
    public Location getBaseLocation() { throw oracle.W.unreached("DynamicRegion.getBaseLocation"); }
    public List<Player> assemblePlayerList(int z) { throw oracle.W.unreached("DynamicRegion.assemblePlayerList"); }
    public void link(DynamicRegion other) { throw oracle.W.unreached("DynamicRegion.link"); }
}
