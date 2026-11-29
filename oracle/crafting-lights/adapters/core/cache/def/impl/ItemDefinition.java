package core.cache.def.impl;
import org.json.simple.JSONObject;
/** Adapter: setOptionHandler is recorded; a declared name of the id (the corpus's table, or the case's own name or null for it), not the cache's. */
public final class ItemDefinition {
    public static final String[][] NAMES = {
        /* NAMES */
    };
    public static boolean setOptionHandler(String name, core.game.interaction.OptionHandler handler) { oracle.W.option(name, handler); return false; }
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public static String declared(int id) {
        String key = Integer.toString(id);
        JSONObject renamed = (JSONObject) oracle.W.state.get("renamed");
        if (renamed.containsKey(key)) return (String) renamed.get(key);
        for (String[] row : NAMES) if (row[0].equals(key)) return row[1];
        return null;
    }
    public String getName() {
        oracle.W.emit("name", id);
        return declared(id);
    }
}
