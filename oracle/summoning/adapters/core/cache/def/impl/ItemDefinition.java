package core.cache.def.impl;
import org.json.simple.JSONObject;
/** Adapter: the case's declared examine text of the id, or null. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    /** Null for an id the case lists in "missingDefs". */
    public static ItemDefinition forId(int id) {
        org.json.simple.JSONArray missing = (org.json.simple.JSONArray) oracle.W.state.get("missingDefs");
        if (missing != null) for (Object m : missing) if (((Number) m).intValue() == id) return null;
        return new ItemDefinition(id);
    }
    /** getHandlers(): a map whose put is recorded. */
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                oracle.W.emit("putHandler", id, key, value.getClass().getName());
                return null;
            }
        };
    }
    /** The case's declared "names" entry of the id, or null. */
    public String getName() {
        JSONObject names = (JSONObject) oracle.W.state.get("names");
        return names == null ? null : (String) names.get(Integer.toString(id));
    }
    public String getExamine() {
        oracle.W.emit("examine", id);
        JSONObject examine = (JSONObject) oracle.W.state.get("examine");
        return examine == null ? null : (String) examine.get(Integer.toString(id));
    }
}
