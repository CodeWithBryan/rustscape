package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: an NPC of the case (its index in the state's "npcs", -1 for one the driver constructs), its id and location. */
public class NPC extends Entity {
    public int index;
    private final int id;
    public NPC(int index, int id, Location location) { this.index = index; this.id = id; this.location = location; }
    @SuppressWarnings("unchecked")
    @Override public Object who() { JSONArray a = new JSONArray(); a.add("npc"); a.add(index); return a; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { W.emit("npcLocation", who()); return location; }
    public void openShop(Player player) { W.emit("openShop", who(), player.index); }
}
