package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: new NPC(id, location), setNeverWalks and init, recorded. */
public class NPC extends Entity {
    private final int id;
    private final Location location;
    private boolean neverWalks;
    public NPC(int id, Location location) {
        this.id = id;
        this.location = location;
        W.emit("newNpc", id, W.loc(location));
    }
    public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public boolean isNeverWalks() { return neverWalks; }
    public void setNeverWalks(boolean neverWalks) {
        W.emit("neverWalks", id, neverWalks);
        this.neverWalks = neverWalks;
    }
    public void init() { W.emit("npcInit", id); }
}
