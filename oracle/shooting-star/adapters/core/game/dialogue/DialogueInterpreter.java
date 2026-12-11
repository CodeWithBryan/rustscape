package core.game.dialogue;
import oracle.W;
/** Adapter: the senders the originals call, recorded with their lines. */
public final class DialogueInterpreter {
    public Object sendDialogue(String... messages) { W.emit("sendDialogue", (Object) messages); return null; }
    public Object sendOptions(Object title, String... options) { W.emit("sendOptions", title, (Object) options); return null; }
    public Object sendItemMessage(int itemId, String... messages) { W.emit("sendItemMessage", itemId, (Object) messages); return null; }
}
