package core.cache.def.impl;

import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import java.util.HashMap;
import java.util.Map;
import oracle.W;

/** Adapter: handler registrations are recorded; the global "talk-to" handler records its use; setCombatDistance is recorded. */
public final class NPCDefinition {
    private final int id;
    private final Object owner;
    public NPCDefinition(int id, Object owner) { this.id = id; this.owner = owner; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id, null); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) { W.emit("handler", "npc", id, key, value.getClass().getSimpleName()); return null; }
        };
    }
    public void setCombatDistance(int distance) { W.emit("combatDistance", owner, distance); }
    private static final OptionHandler TALK = new OptionHandler() {
        @Override public boolean handle(Player player, Node node, String option) { W.emit("defaultTalk", player, node); return true; }
        @Override public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    };
    public static Map<String, OptionHandler> getOptionHandlers() {
        Map<String, OptionHandler> m = new HashMap<>();
        m.put("talk-to", TALK);
        return m;
    }
}
