// ZoneBorders' four-corner constructor (south-west x and y, north-east x and y, as the original stores them), for a
// MapArea's defineAreaBorders; the listener kit's `mapArea` action reads the corners. Not a port of ZoneBorders.
package core.game.world.map.zone;
public class ZoneBorders {
 public final int southWestX,southWestY,northEastX,northEastY;
 public ZoneBorders(int x1,int y1,int x2,int y2){southWestX=x1;southWestY=y1;northEastX=x2;northEastY=y2;}
}
