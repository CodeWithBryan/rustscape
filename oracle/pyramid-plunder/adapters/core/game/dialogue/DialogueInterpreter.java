package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import java.util.Arrays;
import oracle.W;
/** Adapter: the interpreter calls the content makes, recorded. */
public final class DialogueInterpreter {
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    @SuppressWarnings("unchecked")
    public Component sendOptions(Object title, String... options) {
        org.json.simple.JSONArray a = new org.json.simple.JSONArray();
        a.addAll(Arrays.asList(options));
        W.emit("sendOptions", player.index, String.valueOf(title), a);
        return null;
    }
    public void close() {
        W.emit("close", player.index);
        W.dialogues.remove(player.index);
    }
}
