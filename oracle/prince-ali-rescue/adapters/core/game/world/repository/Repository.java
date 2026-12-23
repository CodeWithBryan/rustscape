package core.game.world.repository;
import core.game.node.entity.npc.NPC;
import oracle.W;
/** Adapter: Repository.findNPC(id): the first of the case's NPCs with the id (the original's list order), or null. Recorded. */
public final class Repository {
    public static NPC findNPC(int id) {
        W.emit("findNpc", id);
        for (NPC n : W.npcs) if (n.getId() == id) return n;
        return null;
    }
}
