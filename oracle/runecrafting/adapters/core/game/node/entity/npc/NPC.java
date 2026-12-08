package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: the case's NPC. */
public class NPC extends Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override protected String label() { return "npc"; }
    @Override public int getId() { W.emit("npcId"); return id; }
    /** The id without a record, for the harness. */
    public int id() { return id; }
    public boolean faceTemporary(Entity entity, int ticks) { W.emit("faceTemporary", ticks); return true; }
    public boolean sendChat(String text) { W.emit("chat", text); return true; }
    public boolean visualize(core.game.world.update.flag.context.Animation a, core.game.world.update.flag.context.Graphics g) {
        W.emit("npcVisualize", a.getId(), a.getPriority().name(), g.getId(), g.getHeight());
        return true;
    }
    public UpdateMasks getUpdateMasks() { return new UpdateMasks(); }
    public static final class UpdateMasks { public void reset() { W.emit("npcMasksReset"); } }
}
