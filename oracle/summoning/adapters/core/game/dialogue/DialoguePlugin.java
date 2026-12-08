package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
/** Compile-only adapter for SummoningTrainingRoom's FluffyCutscene and FluffyDialogue, which no case runs: every member throws. */
public abstract class DialoguePlugin implements core.plugin.Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected int stage;
    protected NPC npc;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void player(String... messages) { throw new UnsupportedOperationException("not modelled"); }
    public boolean close() { throw new UnsupportedOperationException("not modelled"); }
    public void end() { throw new UnsupportedOperationException("not modelled"); }
    public void setStage(int stage) { throw new UnsupportedOperationException("not modelled"); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
