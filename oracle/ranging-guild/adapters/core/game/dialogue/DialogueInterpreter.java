package core.game.dialogue;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import oracle.W;
/** Adapter: the interpreter calls recorded with their speaker (the player, ["npc", id] for an NPC, or a bare id). */
public final class DialogueInterpreter {
    public void add(int id, DialoguePlugin plugin) {}
    public Object sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        Object who = entity == null ? null : entity instanceof NPC ? new Object[] { "npc", entity.getId() } : "player";
        W.emit("sendDialogues", who, expression == null ? null : expression.name(), messages);
        return null;
    }
    public Object sendDialogues(int id, FacialExpression expression, String... messages) {
        W.emit("sendDialogues", id, expression == null ? null : expression.name(), messages);
        return null;
    }
    public Object sendDialogue(String... messages) { W.emit("sendDialogue", (Object) messages); return null; }
    public Object sendOptions(Object title, String... options) { W.emit("sendOptions", title, options); return null; }
    public boolean close() { W.emit("close"); return true; }
}
