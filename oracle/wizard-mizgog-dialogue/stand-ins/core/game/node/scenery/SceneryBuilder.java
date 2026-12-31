// Recording stand-in for SceneryBuilder: the content kit's replace(remove, construct) (RestlessGhostPlugin's coffins)
// and replace(remove, construct, restoreTicks) (ImpCatcher.finish's table), recorded as "sceneryReplace" with the
// removed scenery's id and location, the new one's id and (the three-argument form) the ticks; both answer true.
package core.game.node.scenery;
import oracle.Rec;import java.util.Arrays;
public final class SceneryBuilder {
 public static boolean replace(Scenery remove,Scenery construct){
  core.game.world.map.Location l=remove==null?null:remove.getLocation();
  Rec.emit("sceneryReplace",remove==null?null:remove.getId(),l==null?null:Arrays.asList(l.x,l.y,l.z),construct==null?null:construct.getId());return true;}
 public static boolean replace(Scenery remove,Scenery construct,int restoreTicks){
  core.game.world.map.Location l=remove.getLocation();
  Rec.emit("sceneryReplace",remove.getId(),Arrays.asList(l.x,l.y,l.z),construct.getId(),restoreTicks);return true;}
}
