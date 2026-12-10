package core.game.node.entity.npc;
/** A declared NPC: its name. */
public class NPC extends core.game.node.entity.Entity {
    public String name = "null";
    public NPC(String key, int id) { super(key, id); }
    public String getName() { return name; }
}
