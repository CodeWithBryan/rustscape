package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: each id's handler map; the recording world keeps the order ids are asked for. */
public final class ItemDefinition {
    private static final Map<Integer, ItemDefinition> DEFS = new HashMap<>();
    private final Map<String, Object> handlers = new HashMap<>();
    public static ItemDefinition forId(int id) {
        W.operateIds.add(id);
        return DEFS.computeIfAbsent(id, k -> new ItemDefinition());
    }
    public Map<String, Object> getHandlers() { return handlers; }
}
