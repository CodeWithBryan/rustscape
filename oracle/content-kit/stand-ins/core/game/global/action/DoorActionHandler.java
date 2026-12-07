// Recording stand-in for DoorActionHandler.handleAutowalkDoorWithLocation(player, door, destination)
// (WizardTowerPlugin's tower door), recorded as "autowalkDoor". Not a port of DoorActionHandler.
package core.game.global.action;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.node.scenery.Scenery;import core.game.world.map.Location;
import java.util.Arrays;
public final class DoorActionHandler {
 public static boolean handleAutowalkDoorWithLocation(Player player,Scenery door,Location destination){
  Rec.emit("autowalkDoor",player==null?null:player.oid,destination==null?null:Arrays.asList(destination.x,destination.y,destination.z));return true;}
}
