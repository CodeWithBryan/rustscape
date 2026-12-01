// Recording stand-in for Graphics: the constructors content calls (Graphics(id), Graphics(id, height),
// Graphics(id, height, delay), Graphics.create(id), Graphics.create(id, height)) and Graphics.send(graphic,
// location), recorded as "graphicsSend" with the id and the location. A recorded graphics is [id, height, delay].
package core.game.world.update.flag.context;
import oracle.Rec;import core.game.world.map.Location;import java.util.Arrays;import java.util.List;
public class Graphics {
 private final int id,height,delay;
 public Graphics(int id){this(id,0,0);}
 public Graphics(int id,int height){this(id,height,0);}
 public Graphics(int id,int height,int delay){this.id=id;this.height=height;this.delay=delay;}
 public static Graphics create(int id){return new Graphics(id);}
 public static Graphics create(int id,int height){return new Graphics(id,height);}
 public List<Object> rec(){return Arrays.asList(id,height,delay);}
 public static void send(Graphics graphic,Location l){Rec.emit("graphicsSend",graphic==null?null:graphic.id,l==null?null:Arrays.asList(l.x,l.y,l.z));}
}
