package core.game.node.item;
// An item of the case: its id and amount; getName is the case's "names" by id.
public class Item extends core.game.node.Node {
    private final int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { super(null, null); this.id = id; this.amount = amount; }
    public int getAmount() { return amount; }
    public String getName() {
        oracle.W.emit("item_name", id);
        Object all = oracle.W.state.get("names");
        Object v = all == null ? null : ((org.json.simple.JSONObject) all).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
}
