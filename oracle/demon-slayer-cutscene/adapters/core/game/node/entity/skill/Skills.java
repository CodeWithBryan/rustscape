package core.game.node.entity.skill;
/** Adapter: the constant DarkWizardNPC names; setLevel is recorded. */
public final class Skills {
    public static final int MAGIC = 6;
    private final core.game.node.entity.Entity owner;
    public Skills(core.game.node.entity.Entity owner) { this.owner = owner; }
    public void setLevel(int skill, int level) { oracle.W.emit("setLevel", oracle.W.label(owner), skill, level); }
}
