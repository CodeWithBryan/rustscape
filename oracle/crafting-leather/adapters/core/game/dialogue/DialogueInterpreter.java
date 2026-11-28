package core.game.dialogue;
import core.game.component.Component;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: a recorded open, a recorded sendDialogue and a recorded add. Nothing is opened or looked up. */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    public boolean open(int key, Object... args) {
        JSONArray all = new JSONArray();
        for (Object a : args) all.add(a);
        W.emit("openDialogue", key, all);
        return true;
    }
    @SuppressWarnings("unchecked")
    public Component sendDialogue(String... messages) {
        JSONArray all = new JSONArray();
        for (String m : messages) all.add(m);
        W.emit("dialogue", all);
        return null;
    }
    public static void add(int id, DialoguePlugin plugin) { W.dialogue(id, plugin); }
}
