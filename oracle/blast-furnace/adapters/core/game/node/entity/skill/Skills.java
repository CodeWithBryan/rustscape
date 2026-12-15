package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the declared levels (static and dynamic) and lifepoints. */
public class Skills {
    public static final int STRENGTH = 2;
    public static final int FIREMAKING = 11;
    public static final int CRAFTING = 12;
    public static final int SMITHING = 13;
    public static final int AGILITY = 16;
    private final String name;

    public Skills(String name) {
        this.name = name;
    }

    public int getStaticLevel(int skill) {
        return W.level(name, "static", skill);
    }

    public int getLevel(int skill) {
        return W.level(name, "levels", skill);
    }

    public int getMaximumLifepoints() {
        return W.num(W.player(name).get("maxLp"));
    }
}
