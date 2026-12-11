package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the declared levels; addExperience recorded (its amount as raw double bits). */
public final class Skills {
    public static final int FIREMAKING = 11, CRAFTING = 12, MINING = 14;
    public int getStaticLevel(int skill) { int l = W.level(skill, false); W.emit("staticLevel", skill, l); return l; }
    public int getLevel(int skill) { int l = W.level(skill, true); W.emit("level", skill, l); return l; }
    public void addExperience(int skill, double experience) { W.emit("addExperience", skill, W.bits(experience)); }
}
