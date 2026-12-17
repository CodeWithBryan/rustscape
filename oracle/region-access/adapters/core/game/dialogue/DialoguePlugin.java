package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/**
 * Adapter: the fields and helpers ShantayDialogue and ShantayGuard use (the player's interpreter, the NPC, the
 * stage; player(...) through the interpreter as the original's), end() and close() recorded; GETrapdoorDialogue
 * too (options through the interpreter, as the original's).
 */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected NPC npc;
    protected DialogueInterpreter interpreter;
    public int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) {
        this.player = player;
        this.interpreter = player == null ? null : player.getDialogueInterpreter();
    }
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract boolean open(Object... args);
    public abstract DialoguePlugin newInstance(Player player);
    public abstract int[] getIds();
    /** The original's body: DialogueInterpreter.add under each id. */
    public void init() {
        for (int id : getIds()) {
            DialogueInterpreter.add(id, this);
        }
    }
    /** The original's body (RugMerchantDialogue's npc(..)). */
    public Component npc(final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
        }
        return interpreter.sendDialogues(npc, npc.getId() > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
    }
    /** interpreter.close(), recorded. */
    public void end() { oracle.W.emit("end"); }
    /** The chatbox closed and 137 opened, finished: recorded. */
    public boolean close() { oracle.W.emit("close"); return true; }
    public Component player(final String... messages) { return interpreter.sendDialogues(player, null, messages); }
    /** The original's body. */
    public Component options(final String... options) { return interpreter.sendOptions("Select an Option", options); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
