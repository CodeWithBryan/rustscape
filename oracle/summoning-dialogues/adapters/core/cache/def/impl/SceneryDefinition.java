package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** forId(id).getHandlers().put(key, handler) is recorded. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("sceneryHandler", id, key, value.getClass().getName());
                return null;
            }
        };
    }
}
