package core.game.node.item;
// new Item(id[, amount]): the id and amount the classes pass.
public class Item {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getId() { return id; }
    public int getAmount() { return amount; }
    public void setAmount(int amount) { throw new UnsupportedOperationException(); }
    public String getName() {
        oracle.W.emit("item_name", id);
        Object names = oracle.W.state.get("names");
        Object v = names == null ? null : ((org.json.simple.JSONObject) names).get(String.valueOf(id));
        return v == null ? "null" : (String) v;
    }
}
