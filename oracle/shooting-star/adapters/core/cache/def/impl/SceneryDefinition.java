package core.cache.def.impl;
import java.util.HashMap;
import oracle.W;
/** Adapter: each handler put recorded with the scenery id; the chart's handler is kept. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public HashMap<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("handler", id, key, value.getClass().getSimpleName());
                oracle.Oracle.option = (core.game.interaction.OptionHandler) value;
                return null;
            }
        };
    }
}
