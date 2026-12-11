package core.game.node.entity.npc;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: an NPC of an id; its chat and shop recorded. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    private final Location location;
    public NPC(int id) { this(id, null); }
    public NPC(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public void sendChat(String text) { W.emit("npcChat", id, text); }
    public void openShop(Player player) { W.emit("openShop", id); }
}
