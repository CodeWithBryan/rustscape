package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: an item definition's handler map; a put is recorded and kept by "item:id:key" for the driver. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("itemHandler", id, key, value.getClass().getSimpleName());
                W.options.put("item:" + id + ":" + key, value);
                return null;
            }
        };
    }
}
