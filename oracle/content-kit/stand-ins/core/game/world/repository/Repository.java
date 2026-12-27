// Recording stand-in for Repository: findNPC(id), recorded as "findNpc" with the id and answered with the first NPC of
// the case's list of that id (null when none), as the world's NPC list would (GoblinGeneralDialogue's other general).
package core.game.world.repository;
import oracle.Rec;import core.game.node.entity.npc.NPC;
public final class Repository {
 public static NPC findNPC(int id){Rec.emit("findNpc",id);for(NPC n:oracle.Oracle.npcs)if(n.rawId==id)return n;return null;}
}
