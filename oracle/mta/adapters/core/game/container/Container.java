package core.game.container;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONObject;
/**
 * Adapter. A player's container (owner set) is the case's declared map id -> amount, every call recorded; its
 * space answers are declared ("space": id -> boolean, "freeSlots"). An owner-less container (the shop's) is an
 * array of items, one id a slot, as the shop's ITEMS fill it.
 */
public class Container {
    private final String owner, kind; private final Item[] items;
    public Container(int size, ContainerType type) { owner = null; kind = null; items = new Item[size]; }
    public Container(String owner, String kind) { this.owner = owner; this.kind = kind; items = null; }
    private JSONObject map() { return W.obj(W.obj(W.player(owner), "containers"), kind); }
    private int held(int id) { return W.num(map(), String.valueOf(id), 0); }
    @SuppressWarnings("unchecked")
    private void put(int id, int amount) { if (amount <= 0) map().remove(String.valueOf(id)); else map().put(String.valueOf(id), (long) amount); }

    public boolean add(Item... add) {
        if (owner == null) { int i = 0; for (Item it : add) items[i++] = new Item(it.getId(), it.getAmount()); return true; }
        boolean ok = true; for (Item it : add) ok &= add(it); return ok;
    }
    public boolean add(Item item) {
        W.emit("add", owner, kind, item.getId(), item.getAmount());
        if (Boolean.FALSE.equals(W.obj(W.player(owner), "space").get(String.valueOf(item.getId())))) return false;
        put(item.getId(), held(item.getId()) + item.getAmount()); return true;
    }
    public boolean add(Item item, Player player) {
        W.emit("addOrDrop", owner, item.getId(), item.getAmount());
        if (!Boolean.FALSE.equals(W.obj(W.player(owner), "space").get(String.valueOf(item.getId())))) put(item.getId(), held(item.getId()) + item.getAmount());
        return true;
    }
    public boolean remove(Item item) {
        if (owner == null) {
            for (int i = 0; i < items.length; i++) if (items[i] != null && items[i].getId() == item.getId()) {
                int left = items[i].getAmount() - item.getAmount();
                if (left <= 0) items[i] = null; else items[i].setAmount(left);
                return true;
            }
            return false;
        }
        W.emit("remove", owner, kind, item.getId(), item.getAmount());
        int h = held(item.getId());
        if (h < item.getAmount()) return false;
        put(item.getId(), h - item.getAmount()); return true;
    }
    public boolean containsItem(Item item) { W.emit("containsItem", owner, kind, item.getId(), item.getAmount()); return held(item.getId()) >= item.getAmount(); }
    public boolean contains(int id, int amount) { W.emit("contains", owner, kind, id, amount); return held(id) >= amount; }
    public int getAmount(Item item) {
        if (owner == null) { int n = 0; for (Item i : items) if (i != null && i.getId() == item.getId()) n += i.getAmount(); return n; }
        W.emit("getAmount", owner, kind, item.getId()); return held(item.getId());
    }
    public int getAmount(int id) { W.emit("getAmount", owner, kind, id); return held(id); }
    public boolean hasSpaceFor(Item item) {
        W.emit("hasSpaceFor", owner, kind, item.getId(), item.getAmount());
        return !Boolean.FALSE.equals(W.obj(W.player(owner), "space").get(String.valueOf(item.getId())));
    }
    public int freeSlots() { W.emit("freeSlots", owner); return W.num(W.player(owner), "freeSlots", 28); }
    public boolean containItems(int id) { return held(id) > 0; }
    public Item get(int slot) { return slot < 0 || slot >= items.length ? null : items[slot]; }
    public Item[] toArray() { return items; }
}
