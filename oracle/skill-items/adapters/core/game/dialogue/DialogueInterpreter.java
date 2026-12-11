package core.game.dialogue;
import oracle.W;
/** Adapter: sendDialogue recorded with its lines. */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    public Object sendDialogue(String... messages) {
        org.json.simple.JSONArray lines = new org.json.simple.JSONArray();
        for (String m : messages) lines.add(m);
        W.emit("sendDialogue", lines);
        return null;
    }
    /** sendDestroyItem(id, message): recorded (its chatbox 94 is not modelled). */
    public Object sendDestroyItem(int id, String message) {
        W.emit("sendDestroyItem", id, message);
        return null;
    }
    /** open(key, args): recorded, then the driver's opener (newInstance and open of the key's plugin). */
    public boolean open(int key, Object... args) {
        W.emit("open", key, args.length);
        return W.opener.apply(key, args);
    }
}
