package core.game.node.item;

/** Adapter: id, amount (settable) and the case's declared name. */
public class Item extends core.game.node.Node {
    private final int id;
    private int amount;
    public Item(int id) { this(id, 1); }
    private final int charge;
    public Item(int id, int amount) { this(id, amount, 1000); }
    public Item(int id, int amount, int charge) { this.id = id; this.amount = amount; this.charge = charge; }
    public int getCharge() { return charge; }
    private int slot = -1;
    public int getSlot() { return slot; }
    public void setSlot(int slot) { this.slot = slot; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public void setAmount(int amount) { this.amount = amount; }
    public String getName() { return oracle.W.itemName(id); }
    /** The case's declared definition: unnoted unless listed in "noted", noteId from "notes" (-1 otherwise). */
    public Definition getDefinition() { return new Definition(id); }
    public int getNoteChange() { int note = getDefinition().getNoteId(); return note > -1 ? note : id; }
    public static final class Definition {
        private final int id;
        Definition(int id) { this.id = id; }
        public boolean isUnnoted() { return !oracle.W.listed("noted", id); }
        public int getNoteId() { return oracle.W.noteId(id); }
    }
}
