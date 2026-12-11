package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: construction, the location write, init and clear recorded. */
public class NPC extends Entity {
    private final int id;
    public NPC(int id) { this.id = id; W.emit("newNpc", id); }
    @Override public int getId() { return id; }
    @Override public void setLocation(Location location) { W.emit("npcLocation", location.json()); super.setLocation(location); }
    public void init() { W.emit("npcInit"); }
    public void clear() { W.emit("npcClear"); }
}
