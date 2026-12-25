package core.game.container;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONObject;
/**
 * Adapter: the player's inventory or bank, a model of the case's "inventory" or "bank" (id -> amount) changed by every
 * add and remove. Each call is recorded with the container's name; add answers false where the case's "full" is set
 * (nothing added), remove false when the amount is not held (nothing removed).
 */
public class Container {
    private final Player player;
    private final String name;
    public Container(Player player, String name) { this.player = player; this.name = name; }
    @SuppressWarnings("unchecked")
    private JSONObject held() {
        JSONObject h = (JSONObject) W.player(player.index).get(name);
        if (h == null) { h = new JSONObject(); W.player(player.index).put(name, h); }
        return h;
    }
    private int amount(int id) { Object v = held().get(String.valueOf(id)); return v == null ? 0 : ((Number) v).intValue(); }
    @SuppressWarnings("unchecked")
    private void setAmount(int id, int amount) {
        if (amount == 0) held().remove(String.valueOf(id)); else held().put(String.valueOf(id), (long) amount);
    }
    public boolean add(Item item) {
        W.emit("add", name, player.index, item.getId(), item.getAmount());
        if (Boolean.TRUE.equals(W.player(player.index).get("full"))) return false;
        setAmount(item.getId(), amount(item.getId()) + item.getAmount());
        return true;
    }
    public boolean remove(Item item) {
        W.emit("remove", name, player.index, item.getId(), item.getAmount());
        int have = amount(item.getId());
        if (have < item.getAmount()) return false;
        setAmount(item.getId(), have - item.getAmount());
        return true;
    }
    public boolean containsItem(Item item) {
        W.emit("containsItem", name, player.index, item.getId(), item.getAmount());
        return amount(item.getId()) >= item.getAmount();
    }
}
