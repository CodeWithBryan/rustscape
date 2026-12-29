// Compile-only stand-in for ForceMovement (FaladorNodePlugin's crevice): every member throws. No corpus runs it: the
// native port refuses the forced movement by name (docs/the-knights-sword.md). Not a port of ForceMovement.
package core.game.node.entity.impl;
public class ForceMovement {
 public ForceMovement(core.game.node.entity.Entity e,core.game.world.map.Location start,core.game.world.map.Location destination,core.game.world.update.flag.context.Animation animation){throw new UnsupportedOperationException("ForceMovement");}
 public void run(core.game.node.entity.Entity e,int speed){throw new UnsupportedOperationException("ForceMovement.run");}
 public void stop(){throw new UnsupportedOperationException("ForceMovement.stop");}
}
