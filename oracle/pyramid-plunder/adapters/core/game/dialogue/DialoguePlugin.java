package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import oracle.W;
/**
 * Adapter: DialoguePlugin's fields and the helpers GuardianMummyDialogue and TarikDialogue call: end() and
 * options() are the original's (the interpreter's close; sendOptions("Select an Option", options)); npcl and playerl are recorded with the expression and the unsplit text (the line split and
 * the interpreter's sendDialogues are the dialogue library's, checked by its own corpora).
 */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    public int stage;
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
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    public void end() {
        if (interpreter != null) {
            interpreter.close();
        }
    }
    public Component options(final String... options) {
        return interpreter.sendOptions("Select an Option", options);
    }
    public Component npcl(FacialExpression expr, String msg) {
        W.emit("npcl", player.index, expr.name(), msg);
        return null;
    }
    public Component playerl(FacialExpression expr, String msg) {
        W.emit("playerl", player.index, expr.name(), msg);
        return null;
    }
}
