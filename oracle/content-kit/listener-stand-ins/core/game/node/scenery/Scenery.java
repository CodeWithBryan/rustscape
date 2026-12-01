// Recording stand-in for a scenery node, for the listener kit: built from the case world's "scenery" entry
// [id, x, y, z] (its oid is its index there). getId() and getLocation() are recorded ("sceneryId",
// "sceneryLocation" with the oid). Not a port of Scenery.
package core.game.node.scenery;
import oracle.Rec;import core.game.world.map.Location;
public class Scenery extends core.game.node.Node {
 public final int oid,rawId,x,y,z;
 public Scenery(int oid,int id,int x,int y,int z){this.oid=oid;this.rawId=id;this.x=x;this.y=y;this.z=z;}
 public int getId(){Rec.emit("sceneryId",oid);return rawId;}
 public Location getLocation(){Rec.emit("sceneryLocation",oid);return new Location(x,y,z);}
}
