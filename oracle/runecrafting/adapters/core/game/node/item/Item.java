package core.game.node.item;
import core.game.node.Node;
import oracle.W;
/** Adapter: id, amount and a recorded charge; the name is the case's declared one. */
public class Item extends Node {
    private final int id, amount;
    private int charge;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this(id, amount, 1000); }
    public Item(int id, int amount, int charge) { this.id = id; this.amount = amount; this.charge = charge; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public int getCharge() { W.emit("getCharge", id); return charge; }
    public void setCharge(int charge) { W.emit("setCharge", id, charge); this.charge = charge; }
    @Override public String getName() { return W.itemName(id); }
    /** The charge without a record, for the harness. */
    public int charge() { return charge; }
}
