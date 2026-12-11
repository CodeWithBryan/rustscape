package core.cache.def.impl;
/** Adapter: forId and the case's declared name. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { return oracle.W.name(id); }
    /** hasRequirement(player, wield, message): the case's `req` (true without one), recorded. */
    public boolean hasRequirement(core.game.node.entity.player.Player player, boolean wield, boolean message) {
        boolean met = !Boolean.FALSE.equals(oracle.W.state.get("req"));
        oracle.W.emit("hasRequirement", id, wield, message, met);
        return met;
    }
    public int getId() { return id; }
    /** getHandlers().put recorded with the item id and the key. */
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                oracle.W.emit("itemHandler", id, key, value.getClass().getSimpleName());
                return null;
            }
        };
    }
}
