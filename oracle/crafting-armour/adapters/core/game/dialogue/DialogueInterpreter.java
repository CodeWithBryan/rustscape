package core.game.dialogue;
import core.game.component.Component;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: a recorded sendDialogue. Nothing is opened. */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    public Component sendDialogue(String... messages) {
        JSONArray all = new JSONArray();
        for (String m : messages) all.add(m);
        W.emit("dialogue", all);
        return null;
    }
}
