package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the pinned skill constants and the declared levels. */
public final class Skills {
    /* SKILL_CONSTANTS */
    public int getLevel(int skill) { W.emit("level", skill); return W.level("dynamic", skill); }
    public int getStaticLevel(int skill) { W.emit("staticLevel", skill); return W.level("static", skill); }
    public int[] getDynamicLevels() {
        W.emit("dynamicLevels");
        int[] levels = new int[25];
        for (int skill = 0; skill < levels.length; skill++) levels[skill] = W.level("dynamic", skill);
        return levels;
    }
}
