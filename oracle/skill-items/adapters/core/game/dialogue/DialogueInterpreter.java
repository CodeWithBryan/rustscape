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
}
