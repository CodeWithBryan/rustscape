// Recording stand-in for StockMarket.openFor(player) (the companion's @JvmStatic member), recorded
// "StockMarket.openFor" with the player's oid. Not a port of StockMarket (crates/server/src/world/grand_exchange).
package content.global.handlers.iface.ge;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class StockMarket {
 public static void openFor(Player player){Rec.emit("StockMarket.openFor",player==null?null:player.oid);}
}
