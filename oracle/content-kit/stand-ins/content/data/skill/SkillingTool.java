// Recording stand-in for SkillingTool (content/data/skill/SkillingTool.java): getHatchet(player), recorded as
// "getHatchet" with the player's oid and answered from the case world's "hatchet" (true: a hatchet the player can use,
// BRONZE_AXE; absent or false: null). Not a port of SkillingTool: the priority list, the levels and the containers it
// reads are the woodcutting port's (gathering/woodcutting.rs).
package content.data.skill;
import oracle.Rec;import core.game.node.entity.player.Player;
public enum SkillingTool {
 BRONZE_AXE;
 public static SkillingTool getHatchet(Player player){Rec.emit("getHatchet",player==null?null:player.oid);return Boolean.TRUE.equals(oracle.Oracle.worldValue("hatchet"))?BRONZE_AXE:null;}
}
