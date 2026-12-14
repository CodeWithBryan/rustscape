// Recording stand-in: TelekineticZone.getZone(player), recorded as "telekineticZone" with the player's oid (the
// original reads the player's zone and builds one when there is none, so it never answers null), and the zone's
// setUp(), recorded as "telekineticSetUp" (MazeGuardianDialogue). The zone itself is world::mta::telekinetic,
// checked by oracle/mta. Not a port of TelekineticZone.
package content.minigame.mta.impl;
import oracle.Rec;import core.game.node.entity.player.Player;
public final class TelekineticZone {
 final int oid;TelekineticZone(int oid){this.oid=oid;}
 public static TelekineticZone getZone(Player player){Rec.emit("telekineticZone",player.oid);return new TelekineticZone(player.oid);}
 public void setUp(){Rec.emit("telekineticSetUp",oid);}
}
