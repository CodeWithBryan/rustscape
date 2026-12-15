package core.game.node.entity.npc;
import core.game.node.Node;
import oracle.W;
/** Adapter: an NPC of an id; its name (the definition's) is the case's "npcNames", recorded. */
public class NPC extends Node {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override public int getId() { return id; }
    public String getName() { W.emit("npcName", id); return W.name("npcNames", id); }
}
