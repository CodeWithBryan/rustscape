// Shell of Scenery: an id at a location.
package core.game.node.scenery;
public class Scenery extends core.game.node.Node {
 private final int id;private final core.game.world.map.Location location;
 public Scenery(int id,core.game.world.map.Location location){this.id=id;this.location=location;}
 public int getId(){return id;}
 public core.game.world.map.Location getLocation(){return location;}
}
