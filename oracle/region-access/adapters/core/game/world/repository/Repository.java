package core.game.world.repository;
import core.game.node.entity.npc.NPC;
import oracle.W;
/** Adapter: Repository.findNPC(id), recorded; an NPC of the id when the case lists it in "found", else null. */
public final class Repository {
    public static NPC findNPC(int id) {
        W.emit("findNPC", id);
        org.json.simple.JSONArray found = (org.json.simple.JSONArray) W.state.get("found");
        if (found == null || !found.contains((long) id)) return null;
        return new NPC(id, core.game.world.map.Location.create(0, 0, 0));
    }
}
