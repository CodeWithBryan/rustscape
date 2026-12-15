package core.game.component;
import oracle.W;
/** Adapter: put and forId(id).setPlugin record the component id with the registrations and keep the plugin for the driver. */
public final class ComponentDefinition {
    private final int id;
    private ComponentDefinition(int id) { this.id = id; }
    public static ComponentDefinition forId(int id) { return new ComponentDefinition(id); }
    public void setPlugin(ComponentPlugin plugin) { put(id, plugin); }
    @SuppressWarnings("unchecked")
    public static void put(int id, ComponentPlugin plugin) {
        org.json.simple.JSONArray row = new org.json.simple.JSONArray();
        row.add("component"); row.add(id);
        W.registrations.add(row);
        W.components.put(id, plugin);
    }
}
