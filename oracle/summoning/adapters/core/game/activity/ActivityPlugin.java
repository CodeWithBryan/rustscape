package core.game.activity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.map.build.DynamicRegion;
/** Adapter: the name the constructor takes; the members FluffyCutscene overrides or calls compile only (they throw). */
public abstract class ActivityPlugin implements core.plugin.Plugin<Player> {
    private final String name;
    protected Player player;
    protected DynamicRegion region;
    protected Location base;
    public ActivityPlugin(String name) { this.name = name; }
    public String getName() { return name; }
    public abstract ActivityPlugin newInstance(Player p) throws Throwable;
    public Location getSpawnLocation() { throw new UnsupportedOperationException("not modelled"); }
    public void configure() { throw new UnsupportedOperationException("not modelled"); }
    public void register() { throw new UnsupportedOperationException("not modelled"); }
    public Location getBase() { throw new UnsupportedOperationException("not modelled"); }
    public void setRegionBase() { throw new UnsupportedOperationException("not modelled"); }
    public void registerRegion(int id) { throw new UnsupportedOperationException("not modelled"); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
