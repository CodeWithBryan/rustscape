package core.game.node.entity.skill;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: the skill ids and the setLevel and addExperience calls, recorded. */
public final class Skills {
    public static final int ATTACK = 0, DEFENCE = 1, STRENGTH = 2, MAGIC = 6;
    private final Entity entity;
    public Skills(Entity entity) { this.entity = entity; }
    public void setLevel(int skill, int level) { W.emit("setLevel", entity.who(), skill, level); }
    public void addExperience(int skill, double experience) { W.emit("addExperience", entity.who(), skill, experience); }
}
