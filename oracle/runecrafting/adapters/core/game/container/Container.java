package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/**
 * Adapter: a default-type, id-sorted container of non-stackable items (the
 * pouches' essence), with the original Container's add, remove, contains,
 * getAmount, freeSlots, get, shift, isEmpty and toArray semantics for such
 * items. A stackable item is outside the model and refused. The real class
 * is pinned by inventory-oracle; this one is a service input.
 */
public class Container {
    private final int capacity;
    private Item[] items;
    public Container(int capacity) { this.capacity = capacity; this.items = new Item[capacity]; }
    private static void plain(Item item) {
        if (W.list("stackable").contains((long) item.getId())) throw new IllegalStateException("stackable item in the pouch model");
    }
    public int freeSlot() {
        for (int i = 0; i < items.length; i++) if (items[i] == null) return i;
        return -1;
    }
    public int itemCount() {
        int n = 0;
        for (Item i : items) if (i != null) n++;
        return n;
    }
    public int freeSlots() { return capacity - itemCount(); }
    public boolean add(Item item) {
        plain(item);
        int maximum = freeSlots();
        if (maximum == 0) return false;
        int amount = Math.min(item.getAmount(), maximum);
        for (int i = 0; i < amount; i++) items[freeSlot()] = new Item(item.getId(), 1, item.charge());
        return true;
    }
    public int getSlot(Item item) {
        if (item == null) return -1;
        for (int i = 0; i < items.length; i++) if (items[i] != null && items[i].getId() == item.getId()) return i;
        return -1;
    }
    public boolean contains(int id, int amount) {
        int count = 0;
        for (Item i : items) if (i != null && i.getId() == id && (count += i.getAmount()) >= amount) return true;
        return false;
    }
    public boolean remove(Item item) {
        int slot = getSlot(item);
        if (slot == -1) return false;
        if (!contains(item.getId(), item.getAmount())) return false;
        if (item.getAmount() < 1) return true;
        plain(item);
        items[slot] = null;
        for (int i = 1; i < item.getAmount(); i++) {
            slot = getSlot(item);
            if (slot == -1) break;
            items[slot] = null;
        }
        return true;
    }
    public int getAmount(int id) {
        int n = 0;
        for (Item i : items) if (i != null && i.getId() == id) n += i.getAmount();
        return n;
    }
    public Item get(int slot) { return slot < 0 || slot >= items.length ? null : items[slot]; }
    public void shift() {
        Item[] old = items;
        items = new Item[capacity];
        for (Item i : old) if (i != null) add(i);
    }
    public boolean isEmpty() {
        for (Item i : items) if (i != null) return false;
        return true;
    }
    public Item[] toArray() { return items; }
}
