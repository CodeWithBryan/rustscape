package core.game.node.entity.npc;
import core.game.world.map.Location;
// An NPC of the case made by the driver: its id and spawn; getLocation is recorded and answered from the case's
// "npc_at", else the spawn.
public abstract class AbstractNPC extends NPC implements core.plugin.Plugin<Object> {
    public final Location spawn;
    public AbstractNPC(int id, Location location) { this(id, location, true); }
    public AbstractNPC(int id, Location location, boolean autoSpawn) {
        this.id = id;
        this.spawn = location;
    }
    @Override public Location getLocation() {
        oracle.W.emit("location", oracle.W.label(this));
        Object at = oracle.W.state.get("npc_at");
        return at == null ? spawn : oracle.W.place(at);
    }
    // The class mapping newInstance fills is not driven.
    public core.plugin.Plugin<Object> newInstance(Object arg) throws Throwable { throw new IllegalStateException("not driven"); }
    public Object fireEvent(String identifier, Object... args) { return null; }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
}
