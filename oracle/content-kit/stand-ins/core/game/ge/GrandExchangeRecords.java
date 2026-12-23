// Recording stand-in for the Grand Exchange records the GrandExchangeClerk dialogue calls:
// GrandExchangeRecords.getInstance(player) (recorded "GrandExchangeRecords.getInstance"), openCollectionBox()
// ("GrandExchangeRecords.openCollectionBox") and openHistoryLog(p) ("GrandExchangeRecords.openHistoryLog", the
// records' player and p). Not a port of GrandExchangeRecords: the records are kept in the "ge-records" attribute and
// the interfaces opened by the Grand Exchange port (crates/server/src/world/grand_exchange).
package core.game.ge;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class GrandExchangeRecords {
 private final Player player;
 private GrandExchangeRecords(Player player){this.player=player;}
 public static GrandExchangeRecords getInstance(Player player){Rec.emit("GrandExchangeRecords.getInstance",player==null?null:player.oid);return new GrandExchangeRecords(player);}
 public void openCollectionBox(){Rec.emit("GrandExchangeRecords.openCollectionBox",player==null?null:player.oid);}
 public void openHistoryLog(Player p){Rec.emit("GrandExchangeRecords.openHistoryLog",player==null?null:player.oid,p==null?null:p.oid);}
}
