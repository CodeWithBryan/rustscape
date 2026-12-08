package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: an NPC class; the base finalizeDeath and the drop table's createDrop are recorded. */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    private final Location location;
    public AbstractNPC(int id, Location location, boolean autoSpawn) { super(id); this.location = location; }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    @Override public Plugin<Object> newInstance(Object arg) { return this; }
    public void setAggressive(boolean aggressive) {}
    public void init() {}
    public void setDefaultBehavior() {}
    public void handleTickActions() {}
    public void finalizeDeath(Entity killer) { W.emit("superFinalizeDeath"); }
    @Override public Location getLocation() { return location; }
    public Definition getDefinition() { return new Definition(); }
    public static final class Definition { public DropTables getDropTables() { return new DropTables(); } }
    public static final class DropTables {
        public void createDrop(Item item, core.game.node.entity.player.Player player, NPC npc, Location l) {
            W.emit("createDrop", item.getId(), l.json());
        }
    }
}
