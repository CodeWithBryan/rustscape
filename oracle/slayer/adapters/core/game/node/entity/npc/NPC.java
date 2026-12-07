package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
/** Adapter: an NPC of the case. */
public class NPC extends Entity {
    private final Skills skills = new Skills(true);
    public NPC(int id) { this.id = id; }
    public NPC(int id, Location location) { this.id = id; }
    public Skills getSkills() { return skills; }
}
