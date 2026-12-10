package core.game.node.item;
/** Adapter: an id, and the definition's name from the case. */
public class Item {
    private final int id;
    public Item(int id) { this.id = id; }
    public int getId() { return id; }
    public Definition getDefinition() { return new Definition(id); }
    public static final class Definition {
        private final int id;
        Definition(int id) { this.id = id; }
        public String getName() { oracle.W.emit("itemName", id); return oracle.W.text("weaponName"); }
    }
}
