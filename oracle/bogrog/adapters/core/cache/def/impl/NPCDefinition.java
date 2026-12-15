package core.cache.def.impl;

import core.game.interaction.OptionHandler;
import java.util.HashMap;
import oracle.W;

/** Adapter: the handler map of an NPC definition, recording put. */
public class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) {
        W.emit("npcDefinition", id);
        return new NPCDefinition(id);
    }
    public java.util.Map<String, OptionHandler> getHandlers() {
        return new HashMap<String, OptionHandler>() {
            @Override public OptionHandler put(String key, OptionHandler value) {
                W.emit("handlerPut", id, key, value.getClass().getName());
                return null;
            }
        };
    }
}
