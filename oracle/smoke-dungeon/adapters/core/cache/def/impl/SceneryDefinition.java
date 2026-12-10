package core.cache.def.impl;

import core.game.interaction.OptionHandler;
import java.util.AbstractMap;
import java.util.Collections;
import java.util.Map;
import java.util.Set;
import oracle.W;

/** Adapter: forId(id).getHandlers().put(key, handler) records the registration. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new AbstractMap<String, Object>() {
            @Override public Object put(String key, Object value) { W.register(id, key, (OptionHandler) value); return null; }
            @Override public Set<Map.Entry<String, Object>> entrySet() { return Collections.emptySet(); }
        };
    }
}
