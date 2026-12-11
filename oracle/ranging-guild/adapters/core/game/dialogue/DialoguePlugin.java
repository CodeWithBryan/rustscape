package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import oracle.W;
/**
 * Adapter: DialoguePlugin's fields and the helpers this content calls, with the original bodies (npc, player,
 * options, end, init) over the recording interpreter. init records the registration and keeps the plugin by key.
 */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected NPC npc;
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
    public int getStage() { return stage; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    public void init() {
        for (int id : getIds()) {
            W.emit("dialogue", id, getClass().getSimpleName());
            W.dialogues.put(id, this);
        }
    }
    public void end() {
        if (interpreter != null) {
            interpreter.close();
        }
    }
    public Object npc(final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
        }
        return interpreter.sendDialogues(npc, npc.getId() > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
    }
    public Object player(final String... messages) {
        return interpreter.sendDialogues(player, null, messages);
    }
    public Object options(final String... options) {
        return interpreter.sendOptions("Select an Option", options);
    }
}
