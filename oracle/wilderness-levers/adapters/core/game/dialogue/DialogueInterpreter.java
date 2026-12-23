package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import oracle.W;
/** Adapter: the plugin table (add recorded), getDialogueKey's body, and the senders, open and close recorded; close ends the open dialogue and file. */
public final class DialogueInterpreter {
    public static final Map<Integer, DialoguePlugin> PLUGINS = new HashMap<>();
    public final List<Topic<?>> activeTopics = new ArrayList<>();
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    public static void add(int id, DialoguePlugin plugin) {
        W.emit("addDialogue", id, plugin.getClass().getName());
        PLUGINS.put(id, plugin);
    }
    public static int getDialogueKey(String name) {
        return 1 << 16 | name.hashCode();
    }
    public boolean open(String dialogueType, Object... args) {
        W.emit("openDialogueKey", dialogueType, getDialogueKey(dialogueType), W.args(args));
        return true;
    }
    public Component sendDialogues(int npcId, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", npcId, expression == null ? null : expression.name(), W.lines(messages));
        return null;
    }
    public Component sendDialogue(String... messages) {
        W.emit("sendDialogue", W.lines(messages));
        return null;
    }
    public Component sendOptions(Object title, String... options) {
        W.emit("sendOptions", String.valueOf(title), W.lines(options));
        return null;
    }
    public boolean close() {
        W.emit("close");
        W.dialogue = null;
        W.file = null;
        return true;
    }
}
