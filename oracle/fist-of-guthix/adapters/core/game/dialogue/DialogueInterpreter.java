package core.game.dialogue;

import core.game.component.Component;
import core.game.node.entity.player.Player;

/** Adapter: the interpreter's senders record what they show; open and close keep the current plugin. */
public class DialogueInterpreter {
    private final Player player;
    public DialoguePlugin current;
    public DialogueInterpreter(Player player) { this.player = player; }
    public Component sendOptions(Object title, String... options) {
        oracle.W.emit("options", player.name, title == null ? null : title.toString(), oracle.W.lines(options));
        return null;
    }
    public Component sendDialogues(int npcId, FacialExpression expression, String... messages) {
        oracle.W.emit("npc", player.name, npcId, expression.name(), oracle.W.lines(messages));
        return null;
    }
    public boolean open(int key, Object... args) {
        DialoguePlugin proto = oracle.W.dialogues.get(key);
        if (proto == null) return false;
        current = proto.newInstance(player);
        return current.open(args);
    }
    public void close() {
        oracle.W.emit("close", player.name);
        current = null;
    }
}
