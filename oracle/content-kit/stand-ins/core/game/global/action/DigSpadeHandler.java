// Recording stand-in for DigSpadeHandler's registry: register(location, action), recorded as "digRegister" with the
// location and the described action, kept per case world (a location already taken answers false, as the original's
// does, unrecorded: no case registers twice); action(location) is the harness's unrecorded lookup for the `dig` op.
// Not a port of DigSpadeHandler (the dig itself, its animation and pulse, are the live world's).
package core.game.global.action;
import oracle.Rec;import java.util.*;
public class DigSpadeHandler {
 static Object world;static Map<List<Integer>,DigAction> actions=new HashMap<>();
 static Map<List<Integer>,DigAction> actions(){if(world!=oracle.Oracle.worldObject()){world=oracle.Oracle.worldObject();actions=new HashMap<>();}return actions;}
 public static boolean register(core.game.world.map.Location l,DigAction action){
  Rec.emit("digRegister",Arrays.asList(l.x,l.y,l.z),oracle.Describe.value(action));
  return actions().putIfAbsent(Arrays.asList(l.x,l.y,l.z),action)==null;}
 public static DigAction action(List<Integer> at){return actions().get(at);}
}
