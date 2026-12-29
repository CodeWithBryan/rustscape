// Recording stand-in for SceneryBuilder (RestlessGhostPlugin's coffins): replace(remove, construct), recorded as
// "sceneryReplace" with the removed scenery's id and location and the new one's id; answers true.
package core.game.node.scenery;
import oracle.Rec;import java.util.Arrays;
public final class SceneryBuilder {
 public static boolean replace(Scenery remove,Scenery construct){
  core.game.world.map.Location l=remove==null?null:remove.getLocation();
  Rec.emit("sceneryReplace",remove==null?null:remove.getId(),l==null?null:Arrays.asList(l.x,l.y,l.z),construct==null?null:construct.getId());return true;}
}
