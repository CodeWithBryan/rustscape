package core.game.dialogue;
import oracle.W;
/** Adapter: the interpreter's open, recorded with its key and arguments. */
public final class DialogueInterpreter {
    public boolean open(int key, Object... args) { W.emit("interpreterOpen", key, W.args(args)); return true; }
}
