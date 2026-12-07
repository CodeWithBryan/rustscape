package core.cache.def.impl;
import oracle.W;
/** Adapter: an item's declared name, its handler map and the global option handlers. */
public class ItemDefinition extends core.cache.def.Definition<Object> {
    private ItemDefinition(int id) { super("item", id); }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { W.emit("itemName", id); return W.name("itemNames", id); }
    public static boolean setOptionHandler(String name, core.game.interaction.OptionHandler handler) {
        W.register("itemGlobal", name, -1, handler.getClass().getName());
        return false;
    }
}
