package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
// forId(id).getHandlers().put(key, handler) is recorded.
public class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public Map<String, Object> getHandlers() {
        final int at = id;
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                oracle.W.emit("item_handler", at, key, value.getClass().getName());
                return null;
            }
        };
    }
}
