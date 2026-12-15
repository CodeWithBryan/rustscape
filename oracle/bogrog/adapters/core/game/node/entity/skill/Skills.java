package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the case's static Summoning level. */
public class Skills {
    public static final int SUMMONING = 23;
    public int getStaticLevel(int skill) {
        W.emit("staticLevel", skill);
        return W.integer("level");
    }
}
