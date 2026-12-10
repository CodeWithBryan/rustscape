package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the constant the handlers read and a recorded addExperience. */
public final class Skills {
    public static final int SMITHING = 13;
    public static final int PRAYER = 5;
    public static final int FARMING = 19;
    public static final int HERBLORE = 15;
    public void addExperience(int slot, double experience, boolean playerMod) { W.emit("addExperience", slot, W.bits(experience), playerMod); }
    public void addExperience(int slot, double experience) { W.emit("addExperience", slot, W.bits(experience)); }
}
