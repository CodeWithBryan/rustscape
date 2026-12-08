package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
// NPCDefinition.forId(id).getHandlers().put(key, handler): recorded.
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public static void setOptionHandler(String option, core.game.interaction.OptionHandler handler) { W.emit("npc_option_handler", option); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) { W.emit("npc_handler", id, key); return null; }
        };
    }
}
