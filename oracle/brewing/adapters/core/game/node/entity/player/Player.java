// Shell of Player: its location is the case's "at".
package core.game.node.entity.player;
public class Player extends core.game.node.entity.Entity {
 public int getId(){throw new AssertionError("player.getId is not read");}
 public core.game.world.map.Location getLocation(){return oracle.W.at();}
}
