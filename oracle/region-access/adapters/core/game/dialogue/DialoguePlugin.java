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
    /**
     * The original's body (DwarvenBoatmanDialogue keeps it): the active topics cleared, the NPC argument, then the
     * interpreter's handle(0, 0); its warning log recorded.
     */
    public boolean open(Object... args) {
        player.getDialogueInterpreter().activeTopics.clear();
        if (args.length > 0 && args[0] instanceof NPC) {
            npc = (NPC) args[0];
        }
        if (npc == null) {
            oracle.W.emit("log", args[0].getClass().getSimpleName() + "Is not assigning an NPC. Whoever did that should fix it.");
        }
        player.getDialogueInterpreter().handle(0, 0);
        return true;
    }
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
    /** The original's body (CartConductorDialogue's npc(..) override calls it). */
    public Component npc(FacialExpression expression, final String... messages) {
        if (npc == null) {
            return interpreter.sendDialogues(getIds()[0], expression, messages);
        }
        return interpreter.sendDialogues(npc, expression, messages);
    }
    /** interpreter.close(), recorded as one row; the interpreter's dialogue and topics are cleared as its close does. */
    public void end() {
        oracle.W.emit("end");
        if (interpreter != null) {
            interpreter.dialogue = null;
            interpreter.activeTopics.clear();
        }
    }
    /** The chatbox closed and 137 opened, finished: recorded. */
    public boolean close() { oracle.W.emit("close"); return true; }
    public Component player(final String... messages) { return interpreter.sendDialogues(player, null, messages); }
    /** The original's body. */
    public Component player(FacialExpression expression, final String... messages) { return interpreter.sendDialogues(player, expression, messages); }
    /** The original's body. */
    public Component npcl(FacialExpression expr, String msg) { return npc(expr, core.api.DialUtilsKt.splitLines(msg, 54)); }
    /** The original's body. */
    public Component playerl(FacialExpression expr, String msg) { return player(expr, core.api.DialUtilsKt.splitLines(msg, 54)); }
    /** loadFile(file): recorded (no topic in this corpus leads to a file). */
    public void loadFile(DialogueFile file) { oracle.W.emit("loadFile"); }
    /** The original's body. */
    public boolean showTopics(Topic<?>... topics) {
        java.util.ArrayList<String> validTopics = new java.util.ArrayList<>();
        for (Topic<?> topic : topics) {
            if (topic instanceof IfTopic && !((IfTopic<?>) topic).getShowCondition()) continue;
            interpreter.activeTopics.add(topic);
            validTopics.add(topic.getText());
        }
        if (validTopics.size() == 0) {
            return true;
        } else if (validTopics.size() == 1) {
            Topic topic = interpreter.activeTopics.get(0);
            if (topic.getToStage() instanceof DialogueFile) {
                DialogueFile topicFile = (DialogueFile) topic.getToStage();
                interpreter.getDialogue().loadFile(topicFile);
            } else if (topic.getToStage() instanceof Integer) {
                stage = (Integer) topic.getToStage();
            }
            player(topic.getText());
            interpreter.activeTopics.clear();
            return false;
        } else {
            options(validTopics.toArray(new String[0]));
            return false;
        }
    }
    /** The original's body. */
    public Component options(final String... options) { return interpreter.sendOptions("Select an Option", options); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
