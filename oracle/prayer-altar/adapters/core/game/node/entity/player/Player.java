// Shell of Player: an entity whose id is not read.
package core.game.node.entity.player;
public class Player extends core.game.node.entity.Entity {
 public int getId(){throw new AssertionError("player.getId is not read");}
}
