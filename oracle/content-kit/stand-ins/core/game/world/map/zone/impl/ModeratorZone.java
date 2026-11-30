// Recording stand-in for ModeratorZone.teleport(player).
package core.game.world.map.zone.impl;
import oracle.Rec;import core.game.node.entity.player.Player;
public class ModeratorZone {
 public static final void teleport(final Player player){Rec.emit("moderatorTeleport",player==null?null:player.oid);}
}
