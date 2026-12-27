package core.game.dialogue;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: sendDialogue(String...), recorded with its lines. */
public final class DialogueInterpreter {
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    @SuppressWarnings("unchecked")
    public Object sendDialogue(String... messages) {
        org.json.simple.JSONArray lines = new org.json.simple.JSONArray();
        for (String m : messages) lines.add(m);
        W.emit("sendDialogue", player.index, lines);
        return null;
    }
}
