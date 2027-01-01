package core.game.world.repository;
import core.game.node.entity.npc.NPC;
/** Adapter: findNPC is recorded; an NPC of the case's "found" ids answers, standing at the case's "foundLoc". */
public final class Repository {
    public static NPC findNPC(int id) {
        oracle.W.emit("findNPC", id);
        org.json.simple.JSONArray found = (org.json.simple.JSONArray) oracle.W.state.get("found");
        if (found == null || !found.contains((long) id)) return null;
        return new NPC(id, oracle.W.location("foundLoc"));
    }
}
