package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.Entity;
/** Adapter: every call is recorded; open answers the case's "opens" (absent: true). An entity line of a null entity
 * fails as the original's (its getShownNPC read). */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    private static org.json.simple.JSONArray lines(String... messages) {
        org.json.simple.JSONArray out = new org.json.simple.JSONArray();
        for (String m : messages) out.add(m);
        return out;
    }
    public static void add(int id, DialoguePlugin plugin) { oracle.W.emit("interpreterAdd", id, plugin.getClass().getName()); }
    public Component sendOptions(Object title, String... options) { oracle.W.emit("sendOptions", title, lines(options)); return null; }
    public Component sendItemMessage(int id, String... messages) { oracle.W.emit("sendItemMessage", id, lines(messages)); return null; }
    public Component sendDialogue(String... messages) { oracle.W.emit("sendDialogue", lines(messages)); return null; }
    public Component sendPlainMessage(boolean hideContinue, String... messages) { oracle.W.emit("sendPlainMessage", hideContinue, lines(messages)); return null; }
    public Component sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        if (entity == null) throw new NullPointerException();
        oracle.W.emit("sendDialogues", oracle.W.label(entity), expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    public Component sendDialogues(int npcId, FacialExpression expression, String... messages) {
        oracle.W.emit("sendDialogues", npcId, expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    @SuppressWarnings("unchecked")
    public boolean open(int id, Object... args) {
        org.json.simple.JSONArray labels = new org.json.simple.JSONArray();
        for (Object a : args) labels.add(oracle.W.label(a));
        oracle.W.emit("interpreterOpen", id, labels);
        return !Boolean.FALSE.equals(oracle.W.state.get("opens"));
    }
    public boolean close() { oracle.W.emit("interpreterClose"); return true; }
}
