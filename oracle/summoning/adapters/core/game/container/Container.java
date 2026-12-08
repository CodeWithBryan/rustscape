package core.game.container;
import core.game.node.item.Item;
import org.json.simple.JSONArray;
/**
 * Adapter: the case's declared slots under a state key (a list of [id, amount] or null), read as capacity, get and
 * the original getAmount (the amounts of the slots holding the id; 0 for null).
 */
public class Container {
    private final String key;
    public Container(String key) { this.key = key; }
    private JSONArray slots() { return (JSONArray) oracle.W.state.get(key); }
    public int capacity() { return slots().size(); }
    public Item get(int slot) {
        JSONArray row = (JSONArray) slots().get(slot);
        return row == null ? null : new Item(((Number) row.get(0)).intValue(), ((Number) row.get(1)).intValue());
    }
    public int getAmount(Item item) {
        if (item == null) return 0;
        int count = 0;
        for (Object o : slots()) {
            JSONArray row = (JSONArray) o;
            if (row != null && ((Number) row.get(0)).intValue() == item.getId()) count += ((Number) row.get(1)).intValue();
        }
        return count;
    }
}
