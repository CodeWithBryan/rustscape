package oracle;

import core.game.node.item.Item;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The declared inventory (28 slots of [id, amount] or null) as a container. */
public final class Inv {
    private final String name;

    public Inv(String name) {
        this.name = name;
    }

    @SuppressWarnings("unchecked")
    private JSONArray slots() {
        JSONObject p = W.map(W.map(W.state, "players"), name);
        JSONArray inv = (JSONArray) p.get("inv");
        if (inv == null) {
            inv = new JSONArray();
            p.put("inv", inv);
        }
        while (inv.size() < 28) inv.add(null);
        return inv;
    }

    private static boolean stackable(int id) {
        JSONArray s = (JSONArray) W.state.get("stackable");
        if (s == null) return false;
        for (Object o : s) if (W.num(o) == id) return true;
        return false;
    }

    public Item[] toArray() {
        JSONArray slots = slots();
        Item[] out = new Item[28];
        for (int i = 0; i < 28; i++) {
            JSONArray s = (JSONArray) slots.get(i);
            if (s != null) {
                out[i] = new Item(W.num(s.get(0)), W.num(s.get(1)));
                out[i].slot = i;
            }
        }
        return out;
    }

    /** `inventory[slot]`: the slot's item (its slot set), or null. */
    public Item get(int slot) {
        JSONArray s = (JSONArray) slots().get(slot);
        if (s == null) return null;
        Item item = new Item(W.num(s.get(0)), W.num(s.get(1)));
        item.slot = slot;
        return item;
    }

    /** `inventory.getAmount(id)`. */
    public int getAmount(int id) {
        return total(id);
    }

    public int getAmount(Item item) {
        return total(item.getId());
    }

    public boolean contains(int id, int amount) {
        return total(id) >= amount;
    }

    public boolean containsItem(Item item) {
        return total(item.getId()) >= item.getAmount();
    }

    /** `inventory.remove(item)`, recorded. */
    public boolean remove(Item item) {
        boolean ok = remove(item.getId(), item.getAmount());
        W.emit("invRemove", name, item.getId(), item.getAmount(), ok);
        return ok;
    }

    /** `inventory.add(item)`, recorded. */
    public boolean add(Item item) {
        boolean ok = add(item.getId(), item.getAmount());
        W.emit("invAdd", name, item.getId(), item.getAmount(), ok);
        return ok;
    }

    public int total(int id) {
        int total = 0;
        for (Object o : slots()) {
            JSONArray s = (JSONArray) o;
            if (s != null && W.num(s.get(0)) == id) total += W.num(s.get(1));
        }
        return total;
    }

    public int freeSlots() {
        int free = 0;
        for (Object o : slots()) if (o == null) free++;
        return free;
    }

    @SuppressWarnings("unchecked")
    public boolean remove(int id, int amount) {
        if (total(id) < amount) return false;
        JSONArray slots = slots();
        int left = amount;
        for (int i = 0; i < 28 && left > 0; i++) {
            JSONArray s = (JSONArray) slots.get(i);
            if (s == null || W.num(s.get(0)) != id) continue;
            int have = W.num(s.get(1));
            int take = Math.min(have, left);
            left -= take;
            if (have - take == 0) slots.set(i, null);
            else s.set(1, have - take);
        }
        return true;
    }

    @SuppressWarnings("unchecked")
    public boolean add(int id, int amount) {
        JSONArray slots = slots();
        if (stackable(id)) {
            for (int i = 0; i < 28; i++) {
                JSONArray s = (JSONArray) slots.get(i);
                if (s != null && W.num(s.get(0)) == id) {
                    s.set(1, W.num(s.get(1)) + amount);
                    return true;
                }
            }
            for (int i = 0; i < 28; i++) {
                if (slots.get(i) == null) {
                    JSONArray s = new JSONArray();
                    s.add(id);
                    s.add(amount);
                    slots.set(i, s);
                    return true;
                }
            }
            return false;
        }
        if (freeSlots() < amount) return false;
        int left = amount;
        for (int i = 0; i < 28 && left > 0; i++) {
            if (slots.get(i) == null) {
                JSONArray s = new JSONArray();
                s.add(id);
                s.add(1);
                slots.set(i, s);
                left--;
            }
        }
        return true;
    }
}
