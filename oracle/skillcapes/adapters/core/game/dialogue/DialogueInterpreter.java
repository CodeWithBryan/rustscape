package core.game.dialogue;
import core.game.node.entity.player.Player;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: records what is opened and sent. */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    public Object sendDialogues(Player player, FacialExpression expression, String... lines) {
        JSONArray all = new JSONArray();
        for (String line : lines) all.add(line);
        W.emit("playerDialogue", expression.name(), all);
        return null;
    }
    public Object sendDialogue(String... lines) {
        if (lines.length != 1) throw new IllegalStateException("one line");
        W.emit("dialogue", lines[0]);
        return null;
    }
    public boolean open(int id, Object... args) { W.emit("open", id); return true; }
}
