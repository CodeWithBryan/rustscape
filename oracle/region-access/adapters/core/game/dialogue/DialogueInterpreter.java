package core.game.dialogue;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;
/**
 * Adapter: open, sendDialogue, sendItemMessage and sendDialogues recorded. The sendDialogues overloads the content
 * calls reach the one every other reaches, as the original's do: (npcId, expression animation, hide, lines), the
 * player as -1 and a null expression as -1.
 */
public final class DialogueInterpreter {
    /** The original's field. */
    public java.util.ArrayList<Topic<?>> activeTopics = new java.util.ArrayList<>();
    /** The open dialogue (the driver's dialogue op sets it, as the original's open does). */
    public DialoguePlugin dialogue;
    public DialoguePlugin getDialogue() { return dialogue; }
    /**
     * The original's handle for a plugin without a file: END_DIALOGUE closes (the chatbox close and 137 are the
     * plugin's recorded close), an active topic by buttonId - 2 sends the player's line and sets its stage, else the
     * plugin's handle(componentId, buttonId - 1). The chatbox-buttonid attribute and the selection event are not
     * covered.
     */
    public void handle(int componentId, int buttonId) {
        if (getDialogue().stage == core.tools.DialogueConstKt.END_DIALOGUE) {
            close();
            return;
        }
        if (!activeTopics.isEmpty() && buttonId >= 2) {
            Topic<?> topic = activeTopics.get(buttonId - 2);
            if (!topic.getSkipPlayer()) sendDialogues(oracle.Oracle.player(), topic.getExpr(), topic.getText());
            if (topic.getToStage() instanceof DialogueFile) {
                dialogue.loadFile((DialogueFile) topic.getToStage());
            } else if (topic.getToStage() instanceof Integer) {
                dialogue.stage = (Integer) topic.getToStage();
            }
            activeTopics.clear();
            if (topic.getSkipPlayer()) handle(componentId, buttonId);
            return;
        }
        dialogue.handle(componentId, buttonId - 1);
    }
    /** The original's close (no chatbox close event): the dialogue's close(), the topics cleared. */
    public boolean close() {
        if (dialogue != null) {
            DialoguePlugin d = dialogue;
            dialogue = null;
            d.close();
        }
        activeTopics.clear();
        return dialogue == null;
    }
    /** DialogueInterpreter.add(id, plugin): recorded as a registration row ["dialogue", id]. */
    @SuppressWarnings("unchecked")
    public static void add(int id, DialoguePlugin plugin) {
        org.json.simple.JSONArray row = new org.json.simple.JSONArray();
        row.add("dialogue"); row.add(id);
        W.registrations.add(row);
    }
    @SuppressWarnings("unchecked")
    public boolean open(int id, Object... args) {
        if (args.length == 0) { W.emit("openDialogue", id); return true; }
        org.json.simple.JSONArray out = new org.json.simple.JSONArray();
        for (Object a : args) out.add(a instanceof core.game.node.entity.npc.NPC ? "npc:" + ((core.game.node.entity.npc.NPC) a).getId() : a);
        W.emit("openDialogue", id, out);
        return true;
    }
    public core.game.component.Component sendOptions(Object title, String... options) {
        W.emit("sendOptions", title, W.lines(options));
        return null;
    }
    public void sendDialogue(String... lines) { W.emit("sendDialogue", W.lines(lines)); }
    public core.game.component.Component sendItemMessage(core.game.node.item.Item item, String... messages) { W.emit("sendItemMessage", item.getId(), W.lines(messages)); return null; }
    public core.game.component.Component sendItemMessage(int itemId, String... messages) { W.emit("sendItemMessage", itemId, W.lines(messages)); return null; }
    public core.game.component.Component sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        return sendDialogues(entity instanceof Player ? -1 : entity.getId(), expression == null ? -1 : expression.getAnimationId(), false, messages);
    }
    public core.game.component.Component sendDialogues(int npcId, FacialExpression expression, String... messages) {
        return sendDialogues(npcId, expression == null ? -1 : expression.getAnimationId(), false, messages);
    }
    public core.game.component.Component sendDialogues(int npcId, FacialExpression expression, boolean hide, String... messages) {
        return sendDialogues(npcId, expression == null ? -1 : expression.getAnimationId(), hide, messages);
    }
    public core.game.component.Component sendDialogues(int npcId, int expression, boolean hide, String... messages) {
        W.emit("sendDialogues", npcId, expression, hide, W.lines(messages));
        // The chatbox component, never null (the original's sendDialogues opens one; Kotlin callers that return it
        // as a non-null Component rely on it).
        return new core.game.component.Component(npcId == -1 ? 64 : 241);
    }
}
