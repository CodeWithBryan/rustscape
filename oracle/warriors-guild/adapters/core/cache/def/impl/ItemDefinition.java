package core.cache.def.impl;
import java.util.HashMap;
import oracle.W;
/** Adapter: each handler put recorded with the id and kept. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public HashMap<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("item", id, key);
                oracle.Oracle.handlers.put("item:" + id + ":" + key, value);
                return null;
            }
        };
    }
    /** The "wield" handler: its handle is recorded, and it equips the item in the shield slot when `wields` is declared. */
    public static HashMap<String, core.game.interaction.OptionHandler> getOptionHandlers() {
        HashMap<String, core.game.interaction.OptionHandler> out = new HashMap<>();
        out.put("wield", new core.game.interaction.OptionHandler() {
            public boolean handle(core.game.node.entity.player.Player player, core.game.node.Node node, String option) {
                W.emit("wield", (long) player.idx, node.getId(), option);
                if (player.wields) player.getEquipment().slots.put(5, node.getId());
                return true;
            }
            public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
        });
        return out;
    }
}
