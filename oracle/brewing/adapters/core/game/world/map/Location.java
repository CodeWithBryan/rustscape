// Shell of Location: x, y, z, the region id as the original computes it and equality on the three coordinates.
package core.game.world.map;
public class Location extends core.game.node.Node {
 public final int x,y,z;public Location(int x,int y,int z){this.x=x;this.y=y;this.z=z;}
 public static Location create(int x,int y,int z){return new Location(x,y,z);}
 public int getId(){throw new AssertionError("location.getId is not read");}
 public int getX(){return x;}public int getY(){return y;}public int getZ(){return z;}
 public int getRegionId(){return (x>>6)<<8|(y>>6);}
 @Override public boolean equals(Object o){if(!(o instanceof Location))return false;Location l=(Location)o;return l.x==x&&l.y==y&&l.z==z;}
 @Override public int hashCode(){return z<<30|x<<15|y;}
 public java.util.List<Integer> list(){return java.util.Arrays.asList(x,y,z);}
}
