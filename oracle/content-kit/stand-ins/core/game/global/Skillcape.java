// Recording stand-in: Skillcape.purchase(player, skill), recorded as "skillcapePurchase" and answered from the
// case's flag "skillcape" (in "bank", the dialogue-dsl flag map). Not a port of Skillcape.
package core.game.global;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class Skillcape {
 public static boolean purchase(Player player,int skill){Rec.emit("skillcapePurchase",player.oid,skill);return oracle.Oracle.flag("skillcape");}
}
