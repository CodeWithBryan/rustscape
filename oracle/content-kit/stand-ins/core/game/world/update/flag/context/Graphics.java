// Recording stand-in for Graphics: new Graphics(id) and Graphics.send(graphic, location), recorded as
// "graphicsSend" with the id and the location.
package core.game.world.update.flag.context;
import oracle.Rec;import core.game.world.map.Location;import java.util.Arrays;
public class Graphics {
 private final int id;public Graphics(int id){this.id=id;}
 public static void send(Graphics graphic,Location l){Rec.emit("graphicsSend",graphic==null?null:graphic.id,l==null?null:Arrays.asList(l.x,l.y,l.z));}
}
