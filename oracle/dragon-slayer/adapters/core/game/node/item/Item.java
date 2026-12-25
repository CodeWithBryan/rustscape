package core.game.node.item;
import core.game.node.Node;
import oracle.W;
import org.json.simple.JSONObject;
/** Adapter: an item's id and amount; getName() the item definition's name, recorded and answered from the case's "names". */
public class Item extends Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    @Override public String getName() {
        W.emit("itemName", id);
        JSONObject names = (JSONObject) W.state.get("names");
        Object n = names == null ? null : names.get(String.valueOf(id));
        return n == null ? "null" : (String) n;
    }
}
