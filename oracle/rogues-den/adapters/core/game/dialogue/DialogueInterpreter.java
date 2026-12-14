package core.game.dialogue;
import oracle.W;
/** Adapter: records sendDialogues(npcId, expression, messages) with the expression's animation id (-1 for null, as the original's overload computes). */
public final class DialogueInterpreter {
    public Object sendDialogues(int npcId, FacialExpression expression, String... messages) {
        org.json.simple.JSONArray lines = new org.json.simple.JSONArray();
        for (String m : messages) lines.add(m);
        W.emit("npcDialogue", npcId, expression == null ? -1 : expression.ordinal(), lines);
        return null;
    }
}
