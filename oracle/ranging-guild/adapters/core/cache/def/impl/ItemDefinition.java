package core.cache.def.impl;
import oracle.W;
/** Adapter: an item's name from the case's declared "names". */
public final class ItemDefinition {
    private final int id;
    public ItemDefinition(int id) { this.id = id; }
    public String getName() {
        W.emit("itemName", id);
        Object names = W.state.get("names");
        Object name = names == null ? null : ((org.json.simple.JSONObject) names).get(String.valueOf(id));
        return name == null ? "null" : (String) name;
    }
}
