package core.game.dialogue;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONArray;
/**
 * Adapter: the interpreter calls recorded with their speaker (the player's index, an NPC's ["npc", index], or a bare
 * id); open is the driver's.
 */
public final class DialogueInterpreter {
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    @SuppressWarnings("unchecked")
    private static JSONArray lines(String... messages) {
        JSONArray a = new JSONArray();
        for (String m : messages) a.add(m);
        return a;
    }
    private static Object speaker(Entity entity) {
        // The original's `((NPC) entity).getShownNPC(player)` of a null entity.
        if (entity == null) throw new NullPointerException();
        return entity.who();
    }
    public Object sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", speaker(entity), expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    public Object sendDialogues(int id, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", id, expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    public Object sendDialogue(String... messages) { W.emit("sendDialogue", lines(messages)); return null; }
    public Object sendOptions(Object title, String... options) { W.emit("sendOptions", title, lines(options)); return null; }
    public Object sendItemMessage(int itemId, String... messages) { return sendItemMessage(new Item(itemId), messages); }
    public Object sendItemMessage(Item item, String... messages) {
        W.emit("sendItemMessage", item.getId(), item.getAmount(), lines(messages));
        return null;
    }
    public boolean open(int key, Object... args) { return oracle.Oracle.open(player, key, args); }
    public boolean close() { W.emit("close", player.index); W.dialogues.remove(player.index); return true; }
}
