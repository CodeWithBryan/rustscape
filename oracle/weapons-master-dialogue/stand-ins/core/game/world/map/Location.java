// (The Restless Ghost's copy: withinDistance(other, distance) compile-only.)
// The quest kit's Location: the content kit's (its fields and transform, unrecorded), plus the members the quest
// content calls on a location, all unrecorded (the original computes them from its fields): the two-argument
// constructor (plane 0), create, getX/getY/getZ, equals and hashCode by the fields. withinDistance is not modelled
// and fails if a case reaches it.
package core.game.world.map;
public class Location extends core.game.node.Node {
 public final int x,y,z;public Location(int x,int y,int z){this.x=x;this.y=y;this.z=z;}
 public Location(int x,int y){this(x,y,0);}
 public static Location create(int x,int y,int z){return new Location(x,y,z);}
 public Location transform(int dx,int dy,int dz){return new Location(x+dx,y+dy,z+dz);}
 public int getX(){return x;}public int getY(){return y;}public int getZ(){return z;}
 @Override public boolean equals(Object o){if(!(o instanceof Location))return false;Location l=(Location)o;return l.x==x&&l.y==y&&l.z==z;}
 @Override public int hashCode(){return z<<30|x<<15|y;}
 public boolean withinDistance(Location other){throw new IllegalStateException("Location.withinDistance is not modelled by the kit");}
 // withinDistance(other, distance): compile-only (RestlessGhostNPC.tick, the npc-classes corpus's).
 public boolean withinDistance(Location other,int distance){throw new IllegalStateException("Location.withinDistance is not modelled by the kit");}
 @Override public Location getLocation(){return this;}
}
