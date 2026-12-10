package oracle;

import core.game.node.item.Item;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world of one case: answers from the case's declared state. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static JSONObject item(int id) { return (JSONObject) ((JSONObject) state.get("catalog")).get(Integer.toString(id)); }
    public static Item[] items(String container) {
        JSONArray ids = (JSONArray) state.get(container);
        Item[] items = new Item[ids.size()];
        for (int i = 0; i < items.length; i++) {
            Object id = ids.get(i);
            items[i] = id == null ? null : new Item(((Number) id).intValue());
        }
        return items;
    }
}
