package core.game.node.entity.npc;

/** Adapter: an NPC by id; the members a servant uses. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    public int getId() { return id; }
    public void setWalkRadius(int r) { throw oracle.W.unreached("NPC.setWalkRadius"); }
    public void setWalks(boolean w) { throw oracle.W.unreached("NPC.setWalks"); }
    public void init() { throw oracle.W.unreached("NPC.init"); }
}
