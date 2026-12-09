package core.game.dialogue;
import core.game.node.Node;
import oracle.W;
/** Adapter: what the content asks of the player's interpreter, recorded; open answers from the case. */
public final class DialogueInterpreter {
    public boolean open(int key, Object... args) { W.emit("open", key, W.args(args)); return W.flag("opens"); }
    public boolean open(String key, Object... args) { W.emit("open", key, W.args(args)); return W.flag("opens"); }
    public Object sendDialogue(String... messages) { W.emit("sendDialogue", W.lines(messages)); return null; }
    public Object sendDialogues(int npcId, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", npcId, expression == null ? null : expression.name(), W.lines(messages));
        return null;
    }
}
