package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: records what a plugin puts on a definition's handlers and keeps it for the driver. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("sceneryHandler", id, key, value.getClass().getSimpleName());
                W.options.put("scenery|" + id + "|" + key, value);
                return null;
            }
        };
    }
}
