package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
/** Adapter: the fields, the original constructors and player(messages); close() and end() are recorded. */
public abstract class DialoguePlugin implements core.plugin.Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected int stage;
    protected NPC npc;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) {
        this.player = player;
        if (player != null) {
            this.interpreter = player.getDialogueInterpreter();
        }
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    /** The original's body. */
    public Object player(String... messages) { return interpreter.sendDialogues(player, null, messages); }
    public boolean close() { oracle.W.emit("dialogueClose", oracle.W.label(this)); return true; }
    public void end() { oracle.W.emit("dialogueEnd", oracle.W.label(this)); }
    public void setStage(int stage) { this.stage = stage; }
    public int oracleStage() { return stage; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
