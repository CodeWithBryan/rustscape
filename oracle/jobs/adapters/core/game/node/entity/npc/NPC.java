package core.game.node.entity.npc;

/** Adapter: an NPC's id and its definition's name (the case's "npcNames"). Not a port. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override public int getId() { return id; }
    public String getName() { return oracle.W.npcName(id); }
}
