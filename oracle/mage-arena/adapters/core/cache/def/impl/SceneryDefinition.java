package core.cache.def.impl;

import java.util.Map;
import oracle.W;

/** Adapter: a scenery definition's handler map; a put records the registration. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Map<String, Object> getHandlers() { return new W.Handlers("scenery", id); }
}
