package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/**
 * Adapter: an NPC of the case (its index in the state's "npcs"; a created one is ["created", n], a constructed one
 * ["constructed", n]), its id and location. NPC.create, init, clear, setWalks and the base tick are recorded.
 */
public class NPC extends Entity {
    public final String kind;
    public final int index;
    private final int id;
    public NPC(String kind, int index, int id, Location location) { this.kind = kind; this.index = index; this.id = id; this.location = location; }
    public NPC(int index, int id, Location location) { this("npc", index, id, location); }
    @SuppressWarnings("unchecked")
    @Override public Object who() { JSONArray a = new JSONArray(); a.add(kind); a.add(index); return a; }
    @Override public int getId() { return id; }
    /** NPC.create(id, location): a base NPC (no class of these ids is registered here). */
    public static NPC create(int id, Location location) {
        NPC npc = new NPC("created", W.created++, id, location);
        W.emit("npcCreate", id, W.loc(location), npc.who());
        return npc;
    }
    public void init() { W.emit("init", who()); }
    public void clear() { W.emit("clear", who()); }
    public void setWalks(boolean walks) { W.emit("setWalks", who(), walks); }
    public void tick() { W.emit("npcTick", who()); }
}
