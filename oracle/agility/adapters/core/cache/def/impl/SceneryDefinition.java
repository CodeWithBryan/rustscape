package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
// forId(id).getHandlers().put(key, handler) is recorded, and the handler kept for the driver.
public class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    // getVarbitID(): recorded, the case's "object_varbits" by id, else -1.
    public int getVarbitID() {
        oracle.W.emit("scenery_varbit", id);
        return oracle.W.intEntry("object_varbits", id, -1);
    }
    public Map<String, Object> getHandlers() {
        final int at = id;
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                oracle.W.emit("handler", at, key, value.getClass().getName());
                oracle.W.handlers.put(at + ":" + key, value);
                return null;
            }
        };
    }
}
