package core.game.node;
import core.game.node.entity.npc.NPC;
/** A declared node of the case: its key and id. asNpc is the original cast. */
public class Node {
    public final String key;
    public final int id;
    public Node(String key, int id) { this.key = key; this.id = id; }
    public int getId() { return id; }
    public NPC asNpc() { return (NPC) this; }
}
