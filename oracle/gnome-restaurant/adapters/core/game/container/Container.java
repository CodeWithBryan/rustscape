package core.game.container;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONObject;
/**
 * Adapter: a player's inventory or bank, a model of the case's "inventory" or "bank" (id -> amount) changed by every
 * add and remove. Each call is recorded (the bank's with "bank"); add answers false where the case's "full" is set
 * (nothing added), remove false when the amount is not held (nothing removed); the vararg add stops at its first
 * failure, the vararg remove goes on; hasSpaceFor is the case's "space" (default true), freeSlots its "freeSlots".
 */
public class Container {
    private final Player player;
    private final String which;
    public Container(Player player, String which) { this.player = player; this.which = which; }
    private String tag(String call) { return which.equals("inventory") ? call : "bank:" + call; }
    private JSONObject held() { return (JSONObject) W.player(player.index).get(which); }
    private int amount(int id) { Object v = held().get(String.valueOf(id)); return v == null ? 0 : ((Number) v).intValue(); }
    @SuppressWarnings("unchecked")
    private void setAmount(int id, int amount) {
        if (amount == 0) held().remove(String.valueOf(id)); else held().put(String.valueOf(id), (long) amount);
    }
    private boolean put(Item item) {
        if (Boolean.TRUE.equals(W.player(player.index).get("full"))) return false;
        setAmount(item.getId(), amount(item.getId()) + item.getAmount());
        return true;
    }
    private boolean take(Item item) {
        int have = amount(item.getId());
        if (have < item.getAmount()) return false;
        setAmount(item.getId(), have - item.getAmount());
        return true;
    }
    public boolean add(Item item) {
        W.emit(tag("add"), player.index, item.getId(), item.getAmount());
        return put(item);
    }
    public boolean add(Item... items) {
        W.emit(tag("addAll"), player.index, W.items(items));
        for (Item i : items) if (!put(i)) return false;
        return true;
    }
    public boolean remove(Item item) {
        W.emit(tag("remove"), player.index, item.getId(), item.getAmount());
        return take(item);
    }
    public boolean remove(Item... items) {
        W.emit(tag("removeAll"), player.index, W.items(items));
        boolean all = true;
        for (Item i : items) if (!take(i)) all = false;
        return all;
    }
    public boolean containsItem(Item item) {
        W.emit(tag("containsItem"), player.index, item.getId(), item.getAmount());
        return amount(item.getId()) >= item.getAmount();
    }
    public boolean hasSpaceFor(Item... items) {
        W.emit(tag("hasSpaceFor"), player.index, W.items(items));
        return !Boolean.FALSE.equals(W.player(player.index).get("space"));
    }
    public int freeSlots() {
        W.emit(tag("freeSlots"), player.index);
        return W.number(W.player(player.index), "freeSlots");
    }
}
