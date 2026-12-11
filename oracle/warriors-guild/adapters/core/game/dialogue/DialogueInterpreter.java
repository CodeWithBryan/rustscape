package core.game.dialogue;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.util.HashMap;
import oracle.W;
/** Adapter: the senders the classes call, recorded with the player's index and their lines. */
public final class DialogueInterpreter {
    private static final HashMap<Integer, String> NAMES = new HashMap<>();
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    private long idx() { return player.idx; }
    public static int getDialogueKey(String name) {
        int key = 1 << 16 | name.hashCode();
        NAMES.put(key, name);
        return key;
    }
    public Object sendDialogue(String... messages) { W.emit("sendDialogue", idx(), (Object) messages); return null; }
    public Object sendDialogues(int npc, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", idx(), npc, expression == null ? null : expression.name(), (Object) messages);
        return null;
    }
    public Object sendPlainMessage(boolean hideContinue, String... messages) { W.emit("sendPlainMessage", idx(), hideContinue, (Object) messages); return null; }
    public Object sendItemMessage(Item item, String... messages) { W.emit("sendItemMessage", idx(), item.getId(), item.getAmount(), (Object) messages); return null; }
    public Object sendOptions(Object title, String... options) { W.emit("sendOptions", idx(), title, (Object) options); return null; }
    public boolean open(int key, Object... args) { return record(NAMES.containsKey(key) ? NAMES.get(key) : (Object) (long) key, args); }
    public boolean open(String key, Object... args) { return record(key, args); }
    private boolean record(Object key, Object[] args) {
        Object[] out = new Object[args.length];
        for (int i = 0; i < args.length; i++) out[i] = W.value(args[i]);
        W.emit("openDialogue", idx(), key, W.list(out));
        return true;
    }
}
