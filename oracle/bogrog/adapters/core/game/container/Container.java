package core.game.container;

import core.game.node.item.Item;
import oracle.W;

/**
 * Adapter: the inventory as 28 slots. remove takes the amount from the
 * slots in order when enough is held (else false, nothing taken); add
 * stacks onto the first slot of the id, else the first empty slot. A
 * non-positive amount changes nothing. These are service inputs.
 */
public class Container {
    public Item get(int slot) {
        W.emit("invGet", slot);
        if (slot < 0 || slot >= W.slots.length || W.slots[slot] == null) return null;
        return new Item(W.slots[slot][0], W.slots[slot][1]);
    }
    public int getAmount(int id) {
        W.emit("invAmount", id);
        return held(id);
    }
    public boolean remove(Item item) {
        W.emit("invRemove", item.getId(), item.getAmount());
        int amount = item.getAmount();
        if (amount <= 0 || held(item.getId()) < amount) return false;
        for (int i = 0; i < W.slots.length && amount > 0; i++) {
            int[] s = W.slots[i];
            if (s == null || s[0] != item.getId()) continue;
            int take = Math.min(amount, s[1]);
            s[1] -= take;
            amount -= take;
            if (s[1] == 0) W.slots[i] = null;
        }
        return true;
    }
    public boolean add(Item item) {
        W.emit("invAdd", item.getId(), item.getAmount());
        if (item.getAmount() <= 0) return false;
        for (int[] s : W.slots) {
            if (s != null && s[0] == item.getId()) { s[1] += item.getAmount(); return true; }
        }
        for (int i = 0; i < W.slots.length; i++) {
            if (W.slots[i] == null) { W.slots[i] = new int[] { item.getId(), item.getAmount() }; return true; }
        }
        return false;
    }
    private static int held(int id) {
        int n = 0;
        for (int[] s : W.slots) if (s != null && s[0] == id) n += s[1];
        return n;
    }
}
