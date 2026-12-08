// The estate agent's overlay of the kit Location: the same members, plus isInRegion(region) with the original
// body over regionId (Location.kt: x shr 6 shl 8 or (y shr 6)).
// Replaces the dialogue-dsl Location stand-in: the same fields, plus Location.transform (unrecorded: the original
// builds a new Location from its fields).
package core.game.world.map;
public class Location extends core.game.node.Node {
 public final int x,y,z;public Location(int x,int y,int z){this.x=x;this.y=y;this.z=z;}
 public Location transform(int dx,int dy,int dz){return new Location(x+dx,y+dy,z+dz);}
 public int getRegionId(){return x >> 6 << 8 | (y >> 6);}
 public boolean isInRegion(int region){return getRegionId() == region;}
}
