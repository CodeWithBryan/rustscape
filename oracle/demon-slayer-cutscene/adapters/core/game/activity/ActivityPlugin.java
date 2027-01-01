package core.game.activity;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.map.build.DynamicRegion;
/**
 * Adapter: the fields the cutscenes read and write; the framework members they call (setRegionBase, registerRegion,
 * and MapZone's enter, leave and locationUpdate, which the overrides' super calls reach) are recorded; enter and leave
 * answer true. world/activities' own corpus (activities-oracle) covers their bodies.
 */
public abstract class ActivityPlugin implements core.plugin.Plugin<Player> {
    private final String name;
    protected Player player;
    protected DynamicRegion region;
    protected Location base;
    public ActivityPlugin(String name) { this.name = name; }
    public String getName() { return name; }
    public abstract ActivityPlugin newInstance(Player p) throws Throwable;
    public abstract Location getSpawnLocation();
    public void configure() {}
    public void register() {}
    public Location getBase() { return base; }
    /** The driver's: the case's declared base. */
    public void oracleBase(Location base) { this.base = base; }
    public DynamicRegion oracleRegion() { return region; }
    public Player oraclePlayer() { return player; }
    public void setRegionBase() { oracle.W.emit("setRegionBase", oracle.W.label(this)); }
    public void registerRegion(int id) { oracle.W.emit("registerRegion", oracle.W.label(this), id); }
    public boolean enter(Entity e) { oracle.W.emit("enterBase", oracle.W.label(this), oracle.W.label(e)); return true; }
    public boolean leave(Entity e, boolean logout) { oracle.W.emit("leaveBase", oracle.W.label(this), oracle.W.label(e), logout); return true; }
    public void locationUpdate(Entity e, Location last) { oracle.W.emit("locationUpdateBase", oracle.W.label(this), oracle.W.label(e)); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
