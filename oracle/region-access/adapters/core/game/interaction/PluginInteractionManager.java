package core.game.interaction;
import oracle.W;
/** Adapter: register records the plugin's ids and type. */
public final class PluginInteractionManager {
    public enum InteractionType { NPC, OBJECT, USEWITH, ITEM }
    public static void register(PluginInteraction plugin, InteractionType type) {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (int id : plugin.ids) ids.add(id);
        W.emit("registerInteraction", type.name(), ids);
    }
}
