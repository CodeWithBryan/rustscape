// Recording stand-in for the slayer masters, for SlayerMasterDialogue: the six constants with their NPC ids as the
// pinned source declares them; forId (the first master of an NPC id, null for any other) and getNpc are data and
// unrecorded; hasRequirements(player), recorded as "masterHasRequirements" with the master's name and answered from
// the case's "masterRequirements" (absent: true); hasSameTask(master, player), recorded as "masterHasSameTask" and
// answered from the case's "sameTask" (absent: false). Not a port of Master (world::slayer is, with its own corpus).
package content.global.skill.slayer;
import oracle.Rec;import core.game.node.entity.player.Player;
public enum Master {
 TURAEL(8273),MAZCHNA(8274),VANNAKA(1597),CHAELDAR(1598),SUMONA(7780),DURADEL(8275);
 private final int npc;Master(int npc){this.npc=npc;}
 public static Master forId(int id){for(Master m:values())if(m.npc==id)return m;return null;}
 public int getNpc(){return npc;}
 public boolean hasRequirements(Player player){Rec.emit("masterHasRequirements",player.oid,name());return !Boolean.FALSE.equals(oracle.Oracle.worldValue("masterRequirements"));}
 public static boolean hasSameTask(Master master,Player player){Rec.emit("masterHasSameTask",player.oid,master.name());return oracle.Oracle.worldFlag("sameTask");}
}
