package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the declared static levels. */
public class Skills {
    public static final int RUNECRAFTING = 20;
    private final String name;

    public Skills(String name) {
        this.name = name;
    }

    public int getStaticLevel(int skill) {
        return W.level(name, "static", skill);
    }
}
