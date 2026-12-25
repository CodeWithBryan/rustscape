package core.cache.def.impl;

import oracle.W;

/** Adapter: the two configurations hasEquippableItems reads, from the case's "defs". Not a port. */
public class ItemDefinition {
    private final int id;
    public ItemDefinition(int id) { this.id = id; }
    @SuppressWarnings("unchecked")
    public <T> T getConfiguration(String key, T fail) {
        int k = "equipment_slot".equals(key) ? 1 : "weapon_interface".equals(key) ? 2 : -1;
        if (k < 0) throw new IllegalStateException("ItemDefinition configuration " + key + " is not modelled");
        int v = ((Number) W.def(id).get(k)).intValue();
        return v == -1 ? fail : (T) Integer.valueOf(v);
    }
}
