// Ernest the Chicken's copy of the content kit's SceneryBuilder: replace(remove, construct), recorded as
// "sceneryReplace" with the removed scenery's id and location and the new one's id, answering true; plus the
// manor's (DraynorManorPlugin, ErnestTheChickenPlugin): replace(remove, construct, restoreTicks), recorded as
// "sceneryReplaceFor" with the removed scenery's id and location, the new one's id, rotation (null: the old one's),
// location and charge (null: unset), and the ticks; remove(scenery), recorded as "sceneryRemove" with its id and
// location (both null for a null scenery, which the original answers false for); add(scenery), recorded as
// "sceneryAdd" with its id and location (Traiborn's copy: and its type and rotation, null when unset). Not a port of
// SceneryBuilder.
package core.game.node.scenery;
import oracle.Rec;import java.util.Arrays;
public final class SceneryBuilder {
 private static Object at(Scenery s){core.game.world.map.Location l=s==null?null:s.getLocation();return l==null?null:Arrays.asList(l.x,l.y,l.z);}
 public static boolean replace(Scenery remove,Scenery construct){
  Rec.emit("sceneryReplace",remove==null?null:remove.getId(),at(remove),construct==null?null:construct.getId());return true;}
 public static boolean replace(Scenery remove,Scenery construct,int restoreTicks){
  Rec.emit("sceneryReplaceFor",remove==null?null:remove.getId(),at(remove),construct==null?null:construct.getId(),construct==null?null:construct.kitRotation,at(construct),construct==null?null:construct.kitCharge,restoreTicks);return true;}
 public static boolean remove(Scenery scenery){Rec.emit("sceneryRemove",scenery==null?null:scenery.getId(),at(scenery));return scenery!=null;}
 public static Scenery add(Scenery scenery){Rec.emit("sceneryAdd",scenery==null?null:scenery.getId(),at(scenery),scenery==null?null:scenery.kitType,scenery==null?null:scenery.kitRotation);return scenery;}
}
