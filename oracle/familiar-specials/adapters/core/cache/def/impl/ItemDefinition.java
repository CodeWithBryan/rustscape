package core.cache.def.impl;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
// An item's definition (unrecorded): BANKABLE false for the case's "unbankable" ids, noted for its "noted" keys.
public final class ItemDefinition {
    private final int id;
    public ItemDefinition(int id) { this.id = id; }
    @SuppressWarnings("unchecked")
    public <T> T getConfiguration(String key, T fail) {
        Object v = W.state.get("unbankable");
        if (core.game.system.config.ItemConfigParser.BANKABLE.equals(key) && v != null && ((JSONArray) v).contains((long) id)) {
            return (T) Boolean.FALSE;
        }
        return fail;
    }
    public boolean isUnnoted() {
        Object noted = W.state.get("noted");
        return noted == null || !((JSONObject) noted).containsKey(String.valueOf(id));
    }
}
