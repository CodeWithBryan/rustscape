package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
// NPC(id, location): the id and the case's walk radius (unrecorded getters).
public class NPC extends Entity {
    private final int id;
    public NPC(int id, Location location) { this.id = id; this.location = location; }
    public int getId() { return id; }
    public int getWalkRadius() { return W.walkRadius(key); }
}
