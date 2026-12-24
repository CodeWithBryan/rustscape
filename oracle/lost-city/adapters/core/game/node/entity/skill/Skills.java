package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the Crafting constant and hasLevel (the original's static level against the case's "crafting"). Not a port. */
public class Skills {
    public static final int CRAFTING = 12;
    public boolean hasLevel(int skill, int level) {
        W.emit("hasLevel", skill, level);
        return (skill == CRAFTING ? W.integer("crafting", 1) : 1) >= level;
    }
}
