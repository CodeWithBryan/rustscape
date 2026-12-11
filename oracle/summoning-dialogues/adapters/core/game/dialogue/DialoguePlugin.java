package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import oracle.W;
/** The plugin fields the dialogues use; end() is recorded. */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected NPC npc;
    protected int stage;
    protected DialogueInterpreter interpreter;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) {
        this.player = player;
        this.interpreter = player == null ? null : player.getDialogueInterpreter();
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void end() { W.emit("end"); }
    /** DialoguePlugin.options/npc/player, copied. */
    public Object options(final String... options) { return interpreter.sendOptions("Select an Option", options); }
    public Object npc(final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
        }
        return interpreter.sendDialogues(npc, npc.getId() > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
    }
    public Object player(final String... messages) { return interpreter.sendDialogues(player, null, messages); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    public int oracleStage() { return stage; }
    public NPC oracleNpc() { return npc; }
}
