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
        return null;
    }
}
