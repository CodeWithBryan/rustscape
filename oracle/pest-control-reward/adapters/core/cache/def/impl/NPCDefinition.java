package core.cache.def.impl;

import java.util.AbstractMap;
import java.util.Collections;
import java.util.Map;
import java.util.Set;

/** Adapter: getHandlers().put records the registration. */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new AbstractMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                oracle.W.emit("npcHandler", id, key, value.getClass().getSimpleName());
                return null;
            }
            @Override public Set<Map.Entry<String, Object>> entrySet() { return Collections.emptySet(); }
        };
    }
}
