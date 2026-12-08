// A copy of oracle/quest-kit/stand-ins/core/game/global/Skillcape.java (a port has one overlay folder): keep the two alike.
// The quest kit's Skillcape: the content kit's purchase (recorded as "skillcapePurchase", answered from the case's
// flag "skillcape") plus isMaster(player, skill), recorded as "skillcapeMaster" and answered from the case's flag
// "master". Not a port of Skillcape.
package core.game.global;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class Skillcape {
 public static boolean purchase(Player player,int skill){Rec.emit("skillcapePurchase",player.oid,skill);return oracle.Oracle.flag("skillcape");}
 public static boolean isMaster(Player player,int skill){Rec.emit("skillcapeMaster",player.oid,skill);return oracle.Oracle.flag("master");}
}
