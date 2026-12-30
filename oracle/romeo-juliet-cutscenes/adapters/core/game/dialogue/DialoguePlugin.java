package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
/** Adapter: the fields, the original constructors and the original bodies of init, npc(expression, messages) and
 * end; close() is recorded. */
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
    public void init() {
        for (int id : getIds()) {
            DialogueInterpreter.add(id, this);
        }
    }
    public Object npc(FacialExpression expression, final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], expression, messages);
        }
        return interpreter.sendDialogues(npc, expression, messages);
    }
    public boolean close() { oracle.W.emit("dialogueClose", oracle.W.label(this)); return true; }
    public void end() {
        if (interpreter != null) {
            interpreter.close();
        }
    }
    public void setStage(int stage) { this.stage = stage; }
    public int oracleStage() { return stage; }
    public NPC oracleNpc() { return npc; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
