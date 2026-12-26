package core.game.node.entity.skill;

/** Adapter: getLevel(skill) from the case's "levels" (recorded "level"). Not a port. */
public class Skills {
    public static final int MINING = 14;
    public int getLevel(int skill) { oracle.W.emit("level", skill); return oracle.W.level(skill); }
}
