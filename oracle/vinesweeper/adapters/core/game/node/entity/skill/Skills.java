package core.game.node.entity.skill;

import oracle.W;

/** Adapter: declared static levels; addExperience recorded. */
public final class Skills {
    public static final int FARMING = 19;
    public static final int HUNTER = 21;
    private final String name;

    public Skills(String name) {
        this.name = name;
    }

    public int getStaticLevel(int skill) {
        Object o = W.map(W.map(W.map(W.state, "players"), name), "static").get(Integer.toString(skill));
        int level = o == null ? 1 : W.num(o);
        W.emit("getStaticLevel", name, skill, level);
        return level;
    }

    public void addExperience(int skill, double xp) {
        W.emit("addExperience", name, skill, xp);
    }
}
