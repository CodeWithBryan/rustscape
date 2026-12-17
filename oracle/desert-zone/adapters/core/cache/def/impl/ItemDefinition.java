package core.cache.def.impl;

import oracle.W;
import org.json.simple.JSONObject;

/** Adapter: forId(id).getName() answers the case's declared name (the cache's is the item definitions port's). */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() {
        W.emit("itemName", id);
        return (String) ((JSONObject) W.state.get("names")).get(Integer.toString(id));
    }
}
