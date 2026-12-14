// Recording stand-in: MTAShop.open(player), recorded as "mtaShopOpen" with the player's oid (RewardsGuardianDialogue).
// The shop itself is world::mta::shop, checked by oracle/mta. Not a port of MTAShop.
package content.minigame.mta;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class MTAShop {
 public void open(final Player player){Rec.emit("mtaShopOpen",player==null?null:player.oid);if(player==null)throw new NullPointerException();}
}
