// The Restless Ghost's copy of the content kit's Scenery (its id and location) with transform(id), the original's:
// a new Scenery of the id at the same location (RestlessGhostPlugin's coffins). Ernest the Chicken's manor adds
// transform(id, rotation) (a new Scenery with that rotation), setCharge and setLocation (ErnestTheChickenPlugin's
// doors), all unrecorded; the rotation and charge are null until set (the case's scenery has none to read), and
// the kit's SceneryBuilder records them. Demon Slayer's Traiborn adds the original's Scenery(id, location, type,
// rotation) (his closet), the type kept for SceneryBuilder.add's record.
package core.game.node.scenery;
import core.game.world.map.Location;
public class Scenery extends core.game.node.Node {
 private final int id;private Location location;public Integer kitRotation,kitCharge,kitType;
 public Scenery(int id,Location location){this.id=id;this.location=location;}
 public Scenery(int id,Location location,int type,int rotation){this(id,location);kitType=type;kitRotation=rotation;}
 public int getId(){return id;}
 public Location getLocation(){return location;}
 public Scenery transform(int id){Scenery s=new Scenery(id,location);s.kitRotation=kitRotation;return s;}
 public Scenery transform(int id,int rotation){Scenery s=new Scenery(id,location);s.kitRotation=rotation;return s;}
 public void setCharge(int charge){kitCharge=charge;}
 public void setLocation(Location location){this.location=location;}
}
