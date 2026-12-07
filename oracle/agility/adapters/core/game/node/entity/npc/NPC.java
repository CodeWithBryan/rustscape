package core.game.node.entity.npc;
import core.game.world.map.Location;
// NPC.create, init, tick, the walk radius and sendChat are recorded, the NPC labelled by its creation order.
public class NPC extends core.game.node.entity.Entity {
    private int walkRadius;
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
