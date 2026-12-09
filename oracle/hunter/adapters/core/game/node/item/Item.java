package core.game.node.item;
import core.cache.def.impl.ItemDefinition;
import oracle.W;
/** Adapter: an item's id and amount; its name is the definition's. */
public class Item extends core.game.node.Node {
    private final int amount;
    /** The original's idHash (id << 16 | charge): getCharge and setCharge are its bodies. */
    private int idHash;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this(id, amount, 1000); }
    public Item(int id, int amount, int charge) { super(null, null); this.id = id; this.amount = amount; this.idHash = id << 16 | charge; }
    public int getCharge() { return idHash & 0xFFFF; }
    public void setCharge(int charge) { W.emit("setCharge", charge); this.idHash = (idHash >> 16 & 0xFFFF) << 16 | charge; }
    public int getAmount() { return amount; }
    public ItemDefinition getDefinition() { return ItemDefinition.forId(id); }
    @Override public String getName() { return ItemDefinition.forId(id).getName(); }
}
