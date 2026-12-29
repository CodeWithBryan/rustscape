// Recording stand-in for DoorActionHandler: the kit's handleAutowalkDoorWithLocation, plus getDestination(entity,
// door), which WydinDoorPlugin's getDestination returns: compile-only (no case asks a destination; it throws if
// called). Not a port of DoorActionHandler.
package core.game.global.action;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.node.scenery.Scenery;import core.game.world.map.Location;
import java.util.Arrays;
public final class DoorActionHandler {
 public static boolean handleAutowalkDoorWithLocation(Player player,Scenery door,Location destination){
  Rec.emit("autowalkDoor",player==null?null:player.oid,destination==null?null:Arrays.asList(destination.x,destination.y,destination.z));return true;}
 public static Location getDestination(core.game.node.entity.Entity entity,Scenery door){throw new IllegalStateException("DoorActionHandler.getDestination is not modelled");}
}
