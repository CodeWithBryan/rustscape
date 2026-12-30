package core.game.node.item;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: an id and an amount (Item(id) is amount 1); getName answers the case's "names" (absent: "null"), a
 * definition read. */
public class Item extends Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    @Override public Location getLocation() { return null; }
    public String getName() {
        org.json.simple.JSONObject names = (org.json.simple.JSONObject) oracle.W.state.get("names");
        Object n = names == null ? null : names.get(String.valueOf(id));
        return n == null ? "null" : (String) n;
    }
}
