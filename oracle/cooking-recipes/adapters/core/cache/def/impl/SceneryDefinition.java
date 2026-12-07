package core.cache.def.impl;
import java.util.Map;
import oracle.W;
/** Adapter: each definition's handler map, recorded for the driver. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Map<String, Object> getHandlers() { return W.sceneryHandlers(id); }
}
