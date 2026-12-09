package core.cache.def.impl;
import oracle.W;
/** Adapter: an item's declared name, its handler map and the global option handlers. */
public class ItemDefinition extends core.cache.def.Definition<Object> {
    private ItemDefinition(int id) { super("item", id); }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { W.emit("itemName", id); return W.name("itemNames", id); }
    /** The case's "examines" (id -> text). */
    public String getExamine() { W.emit("examine", id); return W.name("examines", id); }
    /** getConfiguration(key, fallback): "bankable" is false for the case's "unbankable" ids, otherwise the fallback. */
    @SuppressWarnings("unchecked")
    public <V> V getConfiguration(String key, V fallback) {
        W.emit("itemConfig", id, key);
        if (!"bankable".equals(key)) throw new IllegalStateException("item config " + key);
        org.json.simple.JSONArray un = (org.json.simple.JSONArray) W.state.get("unbankable");
        if (un != null) for (Object o : un) if (((Number) o).intValue() == id) return (V) Boolean.FALSE;
        return fallback;
    }
    public static boolean setOptionHandler(String name, core.game.interaction.OptionHandler handler) {
        W.register("itemGlobal", name, -1, handler.getClass().getName());
        return false;
    }
}
