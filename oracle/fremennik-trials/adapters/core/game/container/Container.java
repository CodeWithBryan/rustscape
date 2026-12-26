package core.game.container;

import core.game.node.item.Item;
import java.util.List;
import oracle.W;

/** Adapter: a container over the case's stacks (the inventory or the equipment); its changes are recorded. Not a port. */
public class Container {
    private final String name;
    private final List<int[]> stacks;
    public Container(String name, List<int[]> stacks) { this.name = name; this.stacks = stacks; }
    public boolean contains(int id, int amount) { return W.amount(stacks, id) >= amount; }
    public boolean containsItem(Item item) { return contains(item.getId(), item.getAmount()); }
    public int getAmount(int id) { return W.amount(stacks, id); }
    /** Container.containsAtLeastOneItem(int[]): the original body. */
    public boolean containsAtLeastOneItem(int[] itemIds) {
        for (int id : itemIds) {
            if (getAmount(id) > 0)
                return true;
        }
        return false;
    }
    public boolean isEmpty() { return stacks.isEmpty(); }
    public int itemCount() { return stacks.size(); }
    public Item[] toArray() {
        Item[] items = new Item[stacks.size() + 1];
        for (int k = 0; k < stacks.size(); k++) items[k] = new Item(stacks.get(k)[0], stacks.get(k)[1]);
        return items;
    }
    public boolean remove(Item item) {
        boolean done = W.take(stacks, item.getId(), item.getAmount());
        W.emit("containerRemove", name, item.getId(), item.getAmount(), done);
        return done;
    }
    public boolean add(Item item) {
        boolean done = "inventory".equals(name) ? W.give(item.getId(), item.getAmount()) : stacks.add(new int[] {item.getId(), item.getAmount()});
        W.emit("containerAdd", name, item.getId(), item.getAmount(), done);
        return done;
    }
    public void clear() {
        W.emit("containerClear", name);
        stacks.clear();
    }
}
