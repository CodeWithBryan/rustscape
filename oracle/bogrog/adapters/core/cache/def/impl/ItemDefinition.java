package core.cache.def.impl;

import oracle.W;
import org.json.simple.JSONObject;

/** Adapter: an item definition's note id, from the case's "notes" (absent: -1). */
public class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public int getNoteId() {
        W.emit("noteId", id);
        Object v = ((JSONObject) W.state.get("notes")).get(Integer.toString(id));
        return v == null ? -1 : ((Number) v).intValue();
    }
}
