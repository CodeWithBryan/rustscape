package core.cache.def.impl;

import java.util.Map;
import oracle.W;

/** Adapter: an item definition's handler map; a put records the registration. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public Map<String, Object> getHandlers() { return new W.Handlers("item", id); }
}
