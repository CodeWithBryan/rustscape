// Compile-only stand-in for Pathfinder (GoblinGeneralDialogue's Grubfoot walks, cutscene branches only).
package core.game.world.map.path;
public class Pathfinder {
 public static final class Path{public void walk(core.game.node.entity.Entity e){throw new IllegalStateException("Path.walk");}}
 public static Path find(core.game.node.entity.Entity e,core.game.node.Node n){throw new IllegalStateException("Pathfinder.find");}
}
