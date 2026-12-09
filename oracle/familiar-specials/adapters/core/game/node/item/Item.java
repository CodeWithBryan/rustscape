package core.game.node.item;
// new Item(id[, amount]): the id and amount the classes pass; a node (the special's item node has the key "i" and the
// slot the case declares); its definition answers from the case.
public class Item extends core.game.node.Node {
    private final int id;
    private int amount;
    private int slot = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public Item(int id, int amount, int slot) { this(id, amount); this.slot = slot; }
    public int getId() { return id; }
    public int getAmount() { return amount; }
    public int getSlot() { return slot; }
    public void setSlot(int slot) { this.slot = slot; }
    public void setAmount(int amount) { this.amount = amount; }
    public core.cache.def.impl.ItemDefinition getDefinition() { return new core.cache.def.impl.ItemDefinition(id); }
    // getNoteChange(): the case's "noted" map gives the other side's id (unrecorded); otherwise the id itself.
    public int getNoteChange() {
        Object noted = oracle.W.state.get("noted");
        Object v = noted == null ? null : ((org.json.simple.JSONObject) noted).get(String.valueOf(id));
        return v == null ? id : ((Number) v).intValue();
    }
    public String getName() {
        oracle.W.emit("item_name", id);
        Object names = oracle.W.state.get("names");
        Object v = names == null ? null : ((org.json.simple.JSONObject) names).get(String.valueOf(id));
        return v == null ? "null" : (String) v;
    }
}
