package core.game.node.entity.skill;
public final class Skills {
    public static final int SUMMONING = 23;
    public int summoning;
    public int getStaticLevel(int slot) {
        if (slot != SUMMONING) throw new IllegalArgumentException("skill " + slot);
        return summoning;
    }
}
