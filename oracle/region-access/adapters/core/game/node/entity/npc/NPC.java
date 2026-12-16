package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.impl.Properties;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: an NPC of the case, numbered in creation order; its calls are recorded, its answers declared. */
public class NPC extends Entity {
    private final int id;
    private Location location;
    public final int index;
    public boolean active = true;
    private final Properties properties;
    public NPC(int id, Location location) {
        this.id = id;
        this.location = location;
        this.index = W.npcs.size();
        W.npcs.add(this);
        this.properties = new Properties(this, location);
    }
    /** NPC(id): no location yet (KeldagrimCartMethods' cart), recorded. */
    public NPC(int id) {
        this(id, null);
        W.emit("npc", id, index);
    }
    public void setLocation(Location location) { W.emit("npcLocation", index, W.tile(location)); this.location = location; }
    private core.game.world.map.Direction direction;
    public core.game.world.map.Direction getDirection() { return direction; }
    public void setDirection(core.game.world.map.Direction direction) { W.emit("direction", index, direction.name()); this.direction = direction; }
    /** NPC.create's body: the registered AbstractNPC's construct, else a plain NPC. */
    public static NPC create(int id, Location location, Object... objects) {
        NPC n = AbstractNPC.forId(id);
        if (n != null) {
            n = ((AbstractNPC) n).construct(id, location, objects);
        }
        if (n == null) {
            n = new NPC(id, location);
        }
        W.emit("create", id, W.tile(location), n.index, n.getClass().getSimpleName());
        return n;
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    @Override public boolean isActive() { W.emit("isActive", index); return active; }
    public Properties getProperties() { return properties; }
    public void openShop(core.game.node.entity.player.Player player) { W.emit("openShop", id); }
    public void init() { W.emit("init", index); }
    public void clear() { W.emit("clear", index); active = false; }
    public void setRespawn(boolean respawn) { W.emit("setRespawn", index, respawn); }
    public void setWalks(boolean walks) { W.emit("setWalks", index, walks); }
    public boolean inCombat() { W.emit("inCombat", index); return W.npcFlag("inCombat", index); }
}
