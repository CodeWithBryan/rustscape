package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
/** Adapter: create and init are recorded; an NPC is labelled by its id. */
public class NPC extends Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    public static NPC create(int id, Location location, Object... args) {
        oracle.W.emit("npcCreate", id, location.getX(), location.getY(), location.getZ());
        return new NPC(id);
    }
    @Override public int getId() { return id; }
    public void init() { oracle.W.emit("npcInit", oracle.W.label(this)); }
}
