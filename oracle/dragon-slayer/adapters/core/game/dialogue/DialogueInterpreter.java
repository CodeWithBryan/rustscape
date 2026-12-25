package core.game.dialogue;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: the interpreter calls, recorded with their arguments; open answers true (the dialogues have their own corpora). */
public final class DialogueInterpreter {
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    @SuppressWarnings("unchecked")
    private static JSONArray lines(String... messages) {
        JSONArray a = new JSONArray();
        for (String m : messages) a.add(m);
        return a;
    }
    public Object sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", player.index, entity == null ? null : entity.who(), expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    public Object sendDialogue(String... messages) { W.emit("sendDialogue", player.index, lines(messages)); return null; }
    public Object sendItemMessage(int itemId, String... messages) { W.emit("sendItemMessage", player.index, itemId, lines(messages)); return null; }
    @SuppressWarnings("unchecked")
    public boolean open(int key, Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o instanceof Entity ? ((Entity) o).who() : o);
        W.emit("openDialogue", player.index, key, a);
        return true;
    }
}
