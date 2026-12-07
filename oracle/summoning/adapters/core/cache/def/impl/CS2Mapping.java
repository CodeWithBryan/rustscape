package core.cache.def.impl;
import java.util.HashMap;
import org.json.simple.JSONObject;
import oracle.W;
/** Adapter: the case's declared mapping ("cs2": null for none, or its map's string entries), not the cache's. */
public final class CS2Mapping {
    private final HashMap<Integer, Object> map;
    private CS2Mapping(HashMap<Integer, Object> map) { this.map = map; }
    public static CS2Mapping forId(int scriptId) {
        W.emit("cs2", scriptId);
        Object declared = W.state.get("cs2");
        if (declared == null) return null;
        if (Boolean.FALSE.equals(declared)) return new CS2Mapping(null);
        HashMap<Integer, Object> map = new HashMap<>();
        for (Object o : ((JSONObject) declared).entrySet()) {
            java.util.Map.Entry<?, ?> e = (java.util.Map.Entry<?, ?>) o;
            map.put(Integer.parseInt((String) e.getKey()), e.getValue());
        }
        return new CS2Mapping(map);
    }
    public HashMap<Integer, Object> getMap() { return map; }
}
