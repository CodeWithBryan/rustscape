// Recording stand-in for ForceMovement (TearsOfGuthixListeners' rocks): the seven-argument run is recorded
// "ForceMovement.run" with the player's oid, the start and destination, both animations' ids, the direction's name
// and the path speed, and answers a ForceMovement whose endAnimation setter is recorded "ForceMovement.endAnimation"
// with the animation's id (-1 for Animation.RESET's). Every other member throws. Replaces the content kit's
// compile-only stand-in in this build only (oracle/tears-of-guthix-files). Not a port of ForceMovement.
package core.game.node.entity.impl;
import oracle.Rec;import core.game.world.map.Location;import core.game.world.update.flag.context.Animation;
public class ForceMovement {
 private ForceMovement(){}
 public ForceMovement(core.game.node.entity.Entity e,Location start,Location destination,Animation animation){throw new UnsupportedOperationException("ForceMovement");}
 public static ForceMovement run(core.game.node.entity.Entity e,Location start,Location destination,Animation startAnim,Animation animation,core.game.world.map.Direction direction,int pathSpeed){
  Rec.emit("ForceMovement.run",((core.game.node.entity.player.Player)e).oid,start.x,start.y,start.z,destination.x,destination.y,destination.z,startAnim.getId(),animation.getId(),direction.name(),pathSpeed);return new ForceMovement();}
 public Animation getEndAnimation(){throw new UnsupportedOperationException("ForceMovement.getEndAnimation");}
 public void setEndAnimation(Animation a){Rec.emit("ForceMovement.endAnimation",a.getId());}
 public void run(core.game.node.entity.Entity e,int speed){throw new UnsupportedOperationException("ForceMovement.run");}
 public void stop(){throw new UnsupportedOperationException("ForceMovement.stop");}
}
