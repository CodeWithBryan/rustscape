// Ernest the Chicken's copy of the content kit's DoorActionHandler: handleAutowalkDoorWithLocation (recorded
// "autowalkDoor"), plus getSecondDoor(object, entity) (ErnestTheChickenPlugin's doors), recorded as "secondDoor"
// with the door's id and location and answered from the case's "secondDoor" ([id, x, y, z], null when absent).
// Shield of Arrav's copy adds getDestination(player, door) compile-only (ShieldArravPlugin.getDestination, which the
// kit never asks). Not a port of DoorActionHandler.
package core.game.global.action;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.node.scenery.Scenery;import core.game.world.map.Location;
import java.util.Arrays;import java.util.List;
public final class DoorActionHandler {
 public static boolean handleAutowalkDoorWithLocation(Player player,Scenery door,Location destination){
  Rec.emit("autowalkDoor",player==null?null:player.oid,destination==null?null:Arrays.asList(destination.x,destination.y,destination.z));return true;}
 public static Scenery getSecondDoor(Scenery object,core.game.node.entity.Entity entity){Location l=object.getLocation();
  Rec.emit("secondDoor",object.getId(),Arrays.asList(l.x,l.y,l.z));Object v=oracle.Oracle.worldValue("secondDoor");if(!(v instanceof List))return null;
  List<?> s=(List<?>)v;return new Scenery(Rec.n(s.get(0)),new Location(Rec.n(s.get(1)),Rec.n(s.get(2)),Rec.n(s.get(3))));}
 public static Location getDestination(Player player,Scenery door){throw new UnsupportedOperationException("DoorActionHandler.getDestination");}
}
