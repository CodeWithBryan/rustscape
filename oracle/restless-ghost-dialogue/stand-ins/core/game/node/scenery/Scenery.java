// The Restless Ghost's copy of the content kit's Scenery (its id and location) with transform(id), the original's:
// a new Scenery of the id at the same location (RestlessGhostPlugin's coffins).
package core.game.node.scenery;
import core.game.world.map.Location;
public class Scenery extends core.game.node.Node {
 private final int id;private final Location location;
 public Scenery(int id,Location location){this.id=id;this.location=location;}
 public int getId(){return id;}
 public Location getLocation(){return location;}
 public Scenery transform(int id){return new Scenery(id,location);}
}
