// Stand-in for AgilityHandler.walk (DragonSlayer.handleMagicDoor's pulse), recorded as "agilityWalk" with the
// course, the start and end locations, the animation, the experience and the message.
package content.global.skill.agility;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import java.util.Arrays;
import oracle.Rec;
public class AgilityHandler {
 public static void walk(Player player,int courseIndex,Location start,Location end,Animation animation,double experience,String message){
  Rec.emit("agilityWalk",courseIndex,start==null?null:Arrays.asList(start.x,start.y,start.z),end==null?null:Arrays.asList(end.x,end.y,end.z),animation==null?null:animation.getId(),experience,message);
 }
}
