package core.cache.def.impl;
import org.json.simple.JSONObject;
/** Adapter: the case's declared examine text of the id, or null. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getExamine() {
        oracle.W.emit("examine", id);
        JSONObject examine = (JSONObject) oracle.W.state.get("examine");
        return examine == null ? null : (String) examine.get(Integer.toString(id));
    }
}
