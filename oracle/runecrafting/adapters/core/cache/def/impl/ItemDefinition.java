package core.cache.def.impl;
import oracle.W;
/** Adapter: the handlers map records each put with the definition's id. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("itemHandler", id, key, value.getClass().getName());
                return null;
            }
        };
    }
    /** The declared answer. */
    public static boolean canEnterEntrana(core.game.node.entity.player.Player player) {
        W.emit("canEnterEntrana");
        return W.flag("entrana");
    }
}
