package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
/** Adapter: the fields, the original constructors and the original bodies of init, npc(expression, messages),
 * npc(messages), player(messages), options, sendNormalDialogue and end; close() is recorded. */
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
    public Component npc(final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
        }
        return interpreter.sendDialogues(npc, getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
    }
    public Component npc(FacialExpression expression, final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], expression, messages);
        }
        return interpreter.sendDialogues(npc, expression, messages);
    }
    public Component player(final String... messages) {
        return interpreter.sendDialogues(player, null, messages);
    }
    public Component options(final String... options) {
        return interpreter.sendOptions("Select an Option", options);
    }
    public void sendNormalDialogue(Entity entity, FacialExpression expression, String... messages) {
        interpreter.sendDialogues(entity, expression, messages);
    }
    public boolean close() { oracle.W.emit("dialogueClose", oracle.W.label(this)); return true; }
    public void end() {
        if (interpreter != null) {
            interpreter.close();
        }
    }
    public int oracleStage() { return stage; }
    public void oracleSetStage(int stage) { this.stage = stage; }
    public NPC oracleNpc() { return npc; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
