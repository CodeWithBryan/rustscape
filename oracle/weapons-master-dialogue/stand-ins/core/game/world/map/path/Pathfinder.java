// Ernest the Chicken's copy of the content kit's Pathfinder: find(entity, node) recorded as "pathFind" with the
// entity's oid and the destination's location (DraynorManorPlugin's lever pulse), its Path's walk(entity) as
// "pathWalk" with the oid. The path is not computed. Not a port of Pathfinder.
package core.game.world.map.path;
import oracle.Rec;import java.util.Arrays;
public class Pathfinder {
 public static final class Path{public void walk(core.game.node.entity.Entity e){Rec.emit("pathWalk",e==null?null:e.oid());}}
 public static Path find(core.game.node.entity.Entity e,core.game.node.Node n){core.game.world.map.Location l=n==null?null:n.getLocation();
  Rec.emit("pathFind",e==null?null:e.oid(),l==null?null:Arrays.asList(l.x,l.y,l.z));return new Path();}
}
