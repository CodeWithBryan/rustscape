package core.game.world.repository;
import core.game.node.entity.npc.NPC;
/** Adapter: findNPC is recorded; an NPC of the case's "found" ids answers, standing at the case's "foundLoc". */
public final class Repository {
    public static NPC findNPC(int id) {
        oracle.W.emit("findNPC", id);
        org.json.simple.JSONArray found = (org.json.simple.JSONArray) oracle.W.state.get("found");
        if (found == null || !found.contains((long) id)) return null;
        org.json.simple.JSONArray l = (org.json.simple.JSONArray) oracle.W.state.get("foundLoc");
        return new NPC(id, new core.game.world.map.Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue()));
    }
}
