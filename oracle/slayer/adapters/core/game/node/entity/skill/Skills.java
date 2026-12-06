package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the pinned skill constants and the declared levels. */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final boolean npc;
    public Skills(boolean npc) { this.npc = npc; }
    public int getLevel(int skill) { W.emit("level", skill); return W.level(skill); }
    public int getMaximumLifepoints() { W.emit("maxLifepoints"); return W.number("npcLifepoints"); }
}
