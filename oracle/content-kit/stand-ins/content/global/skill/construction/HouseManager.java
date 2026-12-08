// Recording stand-in for a player's HouseManager, as the estate agent reaches it: hasHouse(), getLocation(),
// setLocation(location), getStyle(), redecorate(style) and createNewHouseAt(location), each recorded with the
// player's oid. Its location and style come from the case world's "house" ({"location": name, "style": name};
// absent: NOWHERE and BASIC_WOOD) and change with the calls: createNewHouseAt sets the location and the basic wood
// style (the original redecorates in it), redecorate the style, setLocation the location. Not a port of HouseManager
// (oracle/construction checks the original's data).
package content.global.skill.construction;
import oracle.Rec;import java.util.Map;
public final class HouseManager {
 private final int oid;private HouseLocation location;private HousingStyle style;
 public HouseManager(int oid){this.oid=oid;Object raw=oracle.Oracle.worldValue("house");
  Map<?,?> house=raw instanceof Map?(Map<?,?>)raw:java.util.Collections.emptyMap();
  location=house.get("location")==null?HouseLocation.NOWHERE:HouseLocation.valueOf(String.valueOf(house.get("location")));
  style=house.get("style")==null?HousingStyle.BASIC_WOOD:HousingStyle.valueOf(String.valueOf(house.get("style")));}
 public boolean hasHouse(){Rec.emit("hasHouse",oid);return location!=HouseLocation.NOWHERE;}
 public HouseLocation getLocation(){Rec.emit("houseLocation",oid);return location;}
 public void setLocation(HouseLocation l){Rec.emit("setHouseLocation",oid,l==null?null:l.name());location=l;}
 public HousingStyle getStyle(){Rec.emit("houseStyle",oid);return style;}
 public void redecorate(HousingStyle s){Rec.emit("redecorate",oid,s==null?null:s.name());style=s;}
 public void createNewHouseAt(HouseLocation l){Rec.emit("createNewHouseAt",oid,l==null?null:l.name());style=HousingStyle.BASIC_WOOD;location=l;}
}
