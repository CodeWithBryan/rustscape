package core.game.world.repository;
import core.game.node.entity.npc.NPC;
import oracle.W;
/** Adapter: findNPC answers an NPC of the id when the case declares it in "npcs", else null. */
public final class Repository {
    public static NPC findNPC(int id) {
        W.emit("findNPC", id);
        return W.has("npcs", String.valueOf(id)) ? new NPC(id) : null;
    }
}
