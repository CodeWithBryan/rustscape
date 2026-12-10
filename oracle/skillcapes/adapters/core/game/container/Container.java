package core.game.container;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: one of the player's containers, its slots the case's declared ones. */
public class Container {
    private final String holder;
    public Container(String holder) { this.holder = holder; }
    private JSONArray slots() { return (JSONArray) W.state.get(holder); }
    public int freeSlots() { W.emit("freeSlots"); return W.number("freeSlots"); }
    public boolean containsItem(Item item) {
        W.emit("contains", item.getId(), item.getAmount());
        return item.getId() == 995 && W.number("coins") >= item.getAmount();
    }
    public boolean remove(Item item) { W.emit("remove", item.getId(), item.getAmount()); return W.flag("removes"); }
    @SuppressWarnings("unchecked")
    public boolean add(Item... items) {
        JSONArray all = new JSONArray();
        for (Item item : items) {
            JSONArray pair = new JSONArray();
            pair.add(item.getId()); pair.add(item.getAmount());
            all.add(pair);
        }
        W.emit("add", all);
        return W.flag("adds");
    }
    public Item get(int slot) { throw new IllegalStateException("get"); }
    public Item[] toArray() {
        W.emit("items", holder);
        JSONArray slots = slots();
        Item[] out = new Item[slots.size()];
        for (int i = 0; i < out.length; i++) {
            JSONArray pair = (JSONArray) slots.get(i);
            if (pair == null) continue;
            out[i] = new Item(((Number) pair.get(0)).intValue(), ((Number) pair.get(1)).intValue());
            out[i].setSlot(i);
        }
        return out;
    }
    @SuppressWarnings("unchecked")
    public Item replace(Item item, int slot) {
        W.emit("replace", holder, item.getId(), item.getAmount(), slot);
        JSONArray pair = new JSONArray();
        pair.add(item.getId()); pair.add(item.getAmount());
        slots().set(slot, pair);
        return null;
    }
}
