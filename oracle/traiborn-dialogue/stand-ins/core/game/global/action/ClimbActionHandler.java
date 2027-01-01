// Black Knights' Fortress's copy of the content kit's ClimbActionHandler: climb(player, animation, destination)
// recorded as "climb" with the player's oid, the animation and the destination, and climbLadder(player, ladder,
// option) (BKFortressPlugin's other ladders) recorded as "climbLadder" with the oid, the ladder's id and tile and the
// option. Not a port of ClimbActionHandler.
package core.game.global.action;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;import java.util.Arrays;
public final class ClimbActionHandler {
 public static boolean climb(Player player,Animation animation,Location destination){
  Rec.emit("climb",player==null?null:player.oid,animation==null?null:animation.rec(),destination==null?null:Arrays.asList(destination.x,destination.y,destination.z));return true;}
 public static boolean climbLadder(Player player,core.game.node.scenery.Scenery ladder,String option){
  Rec.emit("climbLadder",player==null?null:player.oid,ladder.getId(),Arrays.asList(ladder.getLocation().x,ladder.getLocation().y,ladder.getLocation().z),option);return true;}
}
