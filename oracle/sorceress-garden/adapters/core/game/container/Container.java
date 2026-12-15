package core.game.container;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONObject;
/**
 * Adapter: the player's inventory, a model of the case's "inventory" (id -> amount) changed by every add and remove.
 * Each call is recorded; add answers false where the case's "full" is set (nothing added), remove false when the
 * amount is not held (nothing removed), freeSlots the case's "freeSlots".
 */
public class Container {
    private final Player player;
    public Container(Player player) { this.player = player; }
    private JSONObject held() { return (JSONObject) W.player(player.index).get("inventory"); }
    private int amount(int id) { Object v = held().get(String.valueOf(id)); return v == null ? 0 : ((Number) v).intValue(); }
    @SuppressWarnings("unchecked")
    private void setAmount(int id, int amount) {
        if (amount == 0) held().remove(String.valueOf(id)); else held().put(String.valueOf(id), (long) amount);
    }
    public boolean add(Item item) {
        W.emit("add", player.index, item.getId(), item.getAmount());
        if (Boolean.TRUE.equals(W.player(player.index).get("full"))) return false;
        setAmount(item.getId(), amount(item.getId()) + item.getAmount());
        return true;
    }
    public boolean remove(Item item) {
        W.emit("remove", player.index, item.getId(), item.getAmount());
        int have = amount(item.getId());
        if (have < item.getAmount()) return false;
        setAmount(item.getId(), have - item.getAmount());
        return true;
    }
    public boolean containsItem(Item item) {
        W.emit("containsItem", player.index, item.getId(), item.getAmount());
        return amount(item.getId()) >= item.getAmount();
    }
    public boolean contains(int id, int amount) {
        W.emit("contains", player.index, id, amount);
        return amount(id) >= amount;
    }
    @SuppressWarnings("unchecked")
    public boolean containItems(int... ids) {
        org.json.simple.JSONArray a = new org.json.simple.JSONArray();
        for (int id : ids) a.add(id);
        W.emit("containItems", player.index, a);
        for (int id : ids) if (amount(id) < 1) return false;
        return true;
    }
    public int getAmount(Item item) {
        W.emit("getAmount", player.index, item.getId());
        return amount(item.getId());
    }
    public int freeSlots() {
        W.emit("freeSlots", player.index);
        return W.number(W.player(player.index), "freeSlots");
    }
    public void refresh() { W.emit("refresh", player.index); }
}
