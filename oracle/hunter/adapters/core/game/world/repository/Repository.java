package core.game.world.repository;
import core.game.node.entity.npc.NPC;
import oracle.W;
/** Adapter: findNPC(id) is the case's first NPC with the id (null when none). */
public final class Repository {
    public static NPC findNPC(int id) {
        W.emit("findNpc", id);
        for (NPC n : W.npcs) if (n.getId() == id) return n;
        return null;
    }
}
