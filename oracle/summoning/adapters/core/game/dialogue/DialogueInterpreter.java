package core.game.dialogue;
import core.game.node.entity.Entity;
/** Adapter: sendDialogue and sendDialogues(entity, expression, messages) are recorded; the rest compiles only. */
public final class DialogueInterpreter {
    @SuppressWarnings("unchecked")
    private static org.json.simple.JSONArray lines(String... messages) {
        org.json.simple.JSONArray out = new org.json.simple.JSONArray();
        for (String m : messages) out.add(m);
        return out;
    }
    public Object sendDialogue(String... messages) { oracle.W.emit("sendDialogue", lines(messages)); return null; }
    public Object sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        oracle.W.emit("sendDialogues", entity == null ? null : entity.getId(), expression == null ? null : expression.name(), lines(messages));
        return null;
    }
    public boolean open(int id, Object... args) { throw new UnsupportedOperationException("not modelled"); }
    public DialoguePlugin getDialogue() { throw new UnsupportedOperationException("not modelled"); }
    public void setDialogue(DialoguePlugin dialogue) { throw new UnsupportedOperationException("not modelled"); }
}
