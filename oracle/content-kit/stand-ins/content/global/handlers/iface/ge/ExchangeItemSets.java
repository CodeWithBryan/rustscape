// Recording stand-in for ExchangeItemSets.openFor(player) (the companion's @JvmStatic member), recorded
// "ExchangeItemSets.openFor" with the player's oid. Not a port of ExchangeItemSets
// (crates/server/src/world/grand_exchange).
package content.global.handlers.iface.ge;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class ExchangeItemSets {
 public static void openFor(Player player){Rec.emit("ExchangeItemSets.openFor",player==null?null:player.oid);}
}
