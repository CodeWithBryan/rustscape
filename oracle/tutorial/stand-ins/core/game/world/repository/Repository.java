// Recording stand-in for Repository.findNPC(id): recorded "findNPC" with the id and answered with the first of the
// case's NPCs ("npcs") of that id, null when it has none. Not a port of Repository.
package core.game.world.repository;
import oracle.Rec;import core.game.node.entity.npc.NPC;
public class Repository {
 public static NPC findNPC(int id){Rec.emit("findNPC",id);for(NPC n:oracle.Oracle.npcs)if(n.rawId==id)return n;return null;}
}
