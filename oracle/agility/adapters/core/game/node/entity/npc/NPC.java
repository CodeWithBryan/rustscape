package core.game.node.entity.npc;
import core.game.world.map.Location;
// NPC.create, init, tick, the walk radius and sendChat are recorded, the NPC labelled by its creation order.
public class NPC extends core.game.node.entity.Entity {
    // setAggressive is SalarinTwistedNPC's constructor's (never constructed).
    public void setAggressive(boolean aggressive) {}
    private int walkRadius;
    public NPC() {}
    /** new NPC(id): recorded, labelled in creation order; its location is its own once set. */
    public NPC(int id) {
        this.id = id;
        oracle.W.npcs.add(this);
        oracle.W.emit("npc_new", oracle.W.label(this), id);
    }
    private Location own;
    /** The harness places a local NPC without recording it. */
    public void place(Location location) { own = location; }
    @Override public Location getLocation() {
        if (own == null) return super.getLocation();
        oracle.W.emit("location", oracle.W.label(this));
        return own;
    }
    @Override public void setLocation(Location location) {
        super.setLocation(location);
        if (id != 0) own = location;
    }
    public boolean isRespawn() { throw new IllegalStateException("not driven"); }
    public boolean isWalks() { throw new IllegalStateException("not driven"); }
    public void setRespawn(boolean respawn) { oracle.W.emit("npc_respawn", oracle.W.label(this), respawn); }
    public void setWalks(boolean walks) { oracle.W.emit("npc_walks", oracle.W.label(this), walks); }
    public void clear() { oracle.W.emit("npc_clear", oracle.W.label(this)); }
    public static NPC create(int id, Location location) {
        NPC npc = new NPC();
        oracle.W.npcs.add(npc);
        oracle.W.emit("npc_create", id, oracle.W.loc(location));
        return npc;
    }
    public void tick() { oracle.W.emit("npc_tick", oracle.W.label(this)); }
    public void init() { oracle.W.emit("npc_init", oracle.W.label(this)); }
    public int getWalkRadius() { return walkRadius; }
    public void setWalkRadius(int radius) { walkRadius = radius; oracle.W.emit("walk_radius", oracle.W.label(this), radius); }
    public boolean sendChat(String text) {
        oracle.W.emit("chat", oracle.W.label(this), text);
        return true;
    }
}
