package core.game.container;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
// A player's inventory or equipment: each member records one event named after the native specials::Host method and
// answers from the case ("inventories", "amounts" and "equipment" by owner key, "freeSlots", "removeFails", "addFails").
public class Container {
    private final String owner, kind;
    public Container(String owner, String kind) { this.owner = owner; this.kind = kind; }
    private static Item item(Object v) {
        if (v == null) return null;
        JSONArray a = (JSONArray) v;
        return new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
    }
    public Item[] toArray() {
        W.emit(kind, owner);
        JSONObject all = (JSONObject) W.state.get("inventories");
        JSONArray items = all == null ? null : (JSONArray) all.get(owner);
        Item[] out = new Item[items == null ? 0 : items.size()];
        for (int i = 0; i < out.length; i++) out[i] = item(items.get(i));
        return out;
    }
    public Item get(int slot) {
        W.emit(kind + "_get", owner, slot);
        JSONObject all = (JSONObject) W.state.get("equipment");
        JSONObject slots = all == null ? null : (JSONObject) all.get(owner);
        return slots == null ? null : item(slots.get(String.valueOf(slot)));
    }
    public Item replace(Item item, int slot) { W.emit(kind + "_replace", owner, item.getId(), item.getAmount(), slot); return null; }
    public int freeSlots() { W.emit("free_slots", owner); return W.number("freeSlots", 28); }
    public boolean remove(Item item) { W.emit(kind + "_remove", owner, item.getId(), item.getAmount()); return !W.flag("removeFails"); }
    // getAmount(id): the case's "amounts" by container kind ("inventory", "bank", "burden") and id, 0 when undeclared.
    public int getAmount(int id) {
        W.emit(kind + "_amount", owner, id);
        JSONObject all = (JSONObject) W.state.get("amounts");
        JSONObject of = all == null ? null : (JSONObject) all.get(kind);
        Object v = of == null ? null : of.get(String.valueOf(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    // hasSpaceFor(Item...): false when the case sets "noSpace".
    public boolean hasSpaceFor(Item... items) {
        JSONArray row = new JSONArray();
        for (Item item : items) row.add(W.list(item.getId(), item.getAmount()));
        W.emit(kind + "_has_space", owner, row);
        return !W.flag("noSpace");
    }
    public boolean add(Item item, core.game.node.entity.player.Player player) {
        W.emit(kind + "_add_or_drop", owner, item.getId(), item.getAmount());
        return !W.flag("addFails");
    }
    public boolean add(Item... items) {
        for (Item item : items) W.emit(kind + "_add", owner, item.getId(), item.getAmount());
        return !W.flag("addFails");
    }
}
