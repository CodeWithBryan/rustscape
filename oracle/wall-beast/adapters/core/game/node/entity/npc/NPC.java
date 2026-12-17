package core.game.node.entity.npc;

/** An NPC: its declared id; the fields the behaviour writes are recorded. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    private boolean neverWalks;
    public NPC(String key, int id) { super(key); this.id = id; }
    public int getId() { return id; }
    public int getWalkRadius() { throw new IllegalStateException("walkRadius read"); }
    public void setWalkRadius(int radius) { oracle.W.emit("walkRadius", key, radius); }
    public boolean isNeverWalks() { return neverWalks; }
    public void setNeverWalks(boolean neverWalks) {
        oracle.W.emit("neverWalks", key, neverWalks);
        this.neverWalks = neverWalks;
    }
    public void reTransform() { oracle.W.emit("reTransform", key); }
}
