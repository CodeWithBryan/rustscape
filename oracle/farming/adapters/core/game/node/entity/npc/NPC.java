package core.game.node.entity.npc;

/** Adapter: an NPC by id. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override public int getId() { return id; }
}
