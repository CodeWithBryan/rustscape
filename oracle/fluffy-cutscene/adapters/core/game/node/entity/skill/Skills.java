package core.game.node.entity.skill;
/** Adapter: the SUMMONING constant and a recorded updateLevel. */
public final class Skills {
    public static final int SUMMONING = 23;
    public int updateLevel(int skill, int amount, int maximum) { oracle.W.emit("updateLevel", skill, amount, maximum); return 0; }
}
