package core.game.node.entity.npc;

/** Adapter: an NPC of an id. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    public int getId() { return id; }
}
