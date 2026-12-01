// Replaces the kit's Location stand-in for listener ports: the same fields and transform, plus the static
// Location.create(x, y, z) (unrecorded: the original builds a new Location from its arguments).
package core.game.world.map;
public class Location extends core.game.node.Node {
 public final int x,y,z;public Location(int x,int y,int z){this.x=x;this.y=y;this.z=z;}
 public static Location create(int x,int y,int z){return new Location(x,y,z);}
 public Location transform(int dx,int dy,int dz){return new Location(x+dx,y+dy,z+dz);}
}
