// Recording stand-in for ClimbActionHandler.climb(player, animation, destination) (WizardTowerPlugin's ladders),
// recorded as "climb" with the player's oid, the animation and the destination. Not a port of ClimbActionHandler.
package core.game.global.action;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;import java.util.Arrays;
public final class ClimbActionHandler {
 public static boolean climb(Player player,Animation animation,Location destination){
  Rec.emit("climb",player==null?null:player.oid,animation==null?null:animation.rec(),destination==null?null:Arrays.asList(destination.x,destination.y,destination.z));return true;}
}
