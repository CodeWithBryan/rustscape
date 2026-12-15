package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the skill ids this content names and hasLevel, recorded, answered from the case's declared levels. */
public final class Skills {
    public static final int AGILITY = 16;
    public boolean hasLevel(int skillId, int level) {
        W.emit("hasLevel", skillId, level);
        return W.level(skillId) >= level;
    }
}
