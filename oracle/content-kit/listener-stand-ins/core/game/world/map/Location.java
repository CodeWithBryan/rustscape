// Replaces the kit's Location stand-in for listener ports: the same fields and transform, plus the static
// Location.create(x, y, z) (unrecorded: the original builds a new Location from its arguments) and the original's
// equality (Location.kt equals/hashCode compare the packed x, y and z: here the three fields).
package core.game.world.map;
public class Location extends core.game.node.Node {
 public final int x,y,z;public Location(int x,int y,int z){this.x=x;this.y=y;this.z=z;}
 public static Location create(int x,int y,int z){return new Location(x,y,z);}
 public Location transform(int dx,int dy,int dz){return new Location(x+dx,y+dy,z+dz);}
 @Override public boolean equals(Object o){if(!(o instanceof Location))return false;Location l=(Location)o;return l.x==x&&l.y==y&&l.z==z;}
 @Override public int hashCode(){return java.util.Objects.hash(x,y,z);}
}
