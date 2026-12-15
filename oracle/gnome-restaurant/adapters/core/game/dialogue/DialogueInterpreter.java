package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: the interpreter calls recorded with their speaker (the player's index or a bare id); open is the driver's. */
public final class DialogueInterpreter {
    private final Player player;
    /** The original senders answer the chatbox component they open (never null); its id is not recorded. */
    private static final Component CHATBOX = new Component(-1);
    public DialogueInterpreter(Player player) { this.player = player; }
    @SuppressWarnings("unchecked")
    private static JSONArray lines(String... messages) {
        JSONArray a = new JSONArray();
        for (String m : messages) a.add(m);
        return a;
    }
    public Component sendDialogues(Player entity, FacialExpression expression, String... messages) {
        if (entity == null) throw new NullPointerException();
        W.emit("sendDialogues", entity.index, expression == null ? null : expression.name(), lines(messages));
        return CHATBOX;
    }
    public Component sendDialogues(int id, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", id, expression == null ? null : expression.name(), lines(messages));
        return CHATBOX;
    }
    public Component sendDialogue(String... messages) { W.emit("sendDialogue", lines(messages)); return CHATBOX; }
    public Component sendOptions(Object title, String... options) { W.emit("sendOptions", title, lines(options)); return CHATBOX; }
    public boolean open(int key, Object... args) { return oracle.Oracle.open(player, key, args); }
    public boolean close() { W.emit("close", player.index); W.dialogues.remove(player.index); return true; }
}
