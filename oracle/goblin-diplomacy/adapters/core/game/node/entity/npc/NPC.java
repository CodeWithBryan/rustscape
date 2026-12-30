package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
/** Adapter: create, init, setWalks and transform are recorded; an NPC is labelled by its id (transform changes it),
 * stands where it was made and is named by the case's "names" (absent: "Npc <id>"). */
public class NPC extends Entity {
    private int id;
    private final Location location;
    public NPC(int id, Location location) { this.id = id; this.location = location; }
    public static NPC create(int id, Location location, Object... args) {
        oracle.W.emit("npcCreate", id, location.getX(), location.getY(), location.getZ());
        return new NPC(id, location);
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public void init() { oracle.W.emit("npcInit", oracle.W.label(this)); }
    public void setWalks(boolean walks) { oracle.W.emit("setWalks", oracle.W.label(this), walks); }
    public void transform(int id) { oracle.W.emit("transform", oracle.W.label(this), id); this.id = id; }
    public String getName() {
        org.json.simple.JSONObject names = (org.json.simple.JSONObject) oracle.W.state.get("names");
        Object n = names == null ? null : names.get(String.valueOf(id));
        return n == null ? "Npc " + id : (String) n;
    }
}
