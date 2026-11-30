// Replaces the dialogue-dsl Location stand-in: the same fields, plus Location.transform (unrecorded: the original
// builds a new Location from its fields).
package core.game.world.map;
public class Location extends core.game.node.Node {
 public final int x,y,z;public Location(int x,int y,int z){this.x=x;this.y=y;this.z=z;}
 public Location transform(int dx,int dy,int dz){return new Location(x+dx,y+dy,z+dz);}
}
