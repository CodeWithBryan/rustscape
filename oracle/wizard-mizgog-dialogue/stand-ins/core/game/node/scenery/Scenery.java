// Stand-in for Scenery: the content kit's (its id and location) plus transform(id) (ImpCatcher.finish's table), the
// same location with another id.
package core.game.node.scenery;
import core.game.world.map.Location;
public class Scenery extends core.game.node.Node {
 private final int id;private final Location location;
 public Scenery(int id,Location location){this.id=id;this.location=location;}
 public int getId(){return id;}
 public Location getLocation(){return location;}
 public Scenery transform(int id){return new Scenery(id,location);}
}
