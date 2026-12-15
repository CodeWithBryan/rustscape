package core.game.interaction;

/** Adapter: register records the plugin's ids under its type. */
public final class PluginInteractionManager {
    public enum InteractionType { ITEM, OBJECT, USEWITH, NPC }
    public static void register(PluginInteraction plugin, InteractionType type) {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (int id : plugin.ids) {
            ids.add(id);
            if (type == InteractionType.OBJECT) oracle.W.objects.put(id, plugin);
        }
        oracle.W.emit("pluginInteraction", type.name(), plugin.getClass().getSimpleName(), ids);
    }
}
