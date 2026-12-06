// Compile-only stand-in for Scenery (WizardTowerPlugin's option handler): its id and location, never built by a case.
package core.game.node.scenery;
import core.game.world.map.Location;
public class Scenery extends core.game.node.Node {
 private final int id;private final Location location;
 public Scenery(int id,Location location){this.id=id;this.location=location;}
 public int getId(){return id;}
 public Location getLocation(){return location;}
}
