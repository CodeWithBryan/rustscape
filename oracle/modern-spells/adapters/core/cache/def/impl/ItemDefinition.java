package core.cache.def.impl;
import oracle.W;
/** Adapter: the case's declared name, tradeable and alchemizable flags and alchemy values (plain reads). */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { return W.itemName(id); }
    public boolean isTradeable() { return Boolean.TRUE.equals(W.def(id, "tradeable")); }
    public boolean isAlchemizable() { return Boolean.TRUE.equals(W.def(id, "alchemizable")); }
    public int getAlchemyValue(boolean high) { Object v = W.def(id, high ? "high" : "low"); return v == null ? 0 : ((Number) v).intValue(); }
}
