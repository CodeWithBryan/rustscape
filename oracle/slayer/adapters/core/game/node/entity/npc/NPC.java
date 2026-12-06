package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
/** Adapter: a killed NPC of the case. */
public final class NPC extends Entity {
    private final int id;
    private final Skills skills = new Skills(true);
    public NPC(int id) { this.id = id; }
    public int getId() { return id; }
    public Skills getSkills() { return skills; }
}
