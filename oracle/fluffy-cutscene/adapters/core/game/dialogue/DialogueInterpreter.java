package core.game.dialogue;
import core.game.node.entity.Entity;
/** Adapter: every call is recorded; getDialogue answers the dialogue last set (the case's "current"). */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    private static org.json.simple.JSONArray lines(String... messages) {
        org.json.simple.JSONArray out = new org.json.simple.JSONArray();
        for (String m : messages) out.add(m);
        return out;
    }
    public Object sendDialogue(String... messages) { oracle.W.emit("sendDialogue", lines(messages)); return null; }
    public Object sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        oracle.W.emit("sendDialogues", oracle.W.label(entity), expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    /** Recorded; answers the case's "opens" (absent: true). */
    public boolean open(int id, Object... args) {
        oracle.W.emit("interpreterOpen", id, args.length == 0 ? null : oracle.W.label(args[0]));
        return !Boolean.FALSE.equals(oracle.W.state.get("opens"));
    }
    public DialoguePlugin getDialogue() { oracle.W.emit("getDialogue"); return oracle.W.current; }
    public void setDialogue(DialoguePlugin dialogue) { oracle.W.emit("setDialogue", oracle.W.label(dialogue)); oracle.W.current = dialogue; }
}
