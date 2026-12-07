package core.cache.def.impl;
// forObjectID is forId; getValue (getVarbit) is recorded and answered from the case's "varbits", getStartBit from its
// "start_bits" (both by varbit id, else 0).
public class VarbitDefinition {
    private final int id;
    private VarbitDefinition(int id) { this.id = id; }
    public static VarbitDefinition forObjectID(int id) { return new VarbitDefinition(id); }
    public int getValue(core.game.node.entity.player.Player player) {
        oracle.W.emit("varbit", id);
        return oracle.W.intEntry("varbits", id, 0);
    }
    public int getStartBit() { return oracle.W.intEntry("start_bits", id, 0); }
}
