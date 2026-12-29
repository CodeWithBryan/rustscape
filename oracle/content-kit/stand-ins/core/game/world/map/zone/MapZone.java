// Recording stand-in for MapZone (ErnestTheChickenPlugin's LeverZone): the name and overlappable flag, configure()
// abstract, registerRegion(id) recorded as "registerRegion" with the zone's name and the region; enter(entity) and
// leave(entity, logout) answer true as the original's do for an entity of no zone type (their player branches set
// nothing a case reads). Not a port of MapZone.
package core.game.world.map.zone;
import oracle.Rec;
public abstract class MapZone {
 private final String name;private final boolean overlappable;
 public MapZone(String name,boolean overlappable){this.name=name;this.overlappable=overlappable;}
 public String getName(){return name;}
 public boolean isOverlappable(){return overlappable;}
 public abstract void configure();
 public void registerRegion(int regionId){Rec.emit("registerRegion",name,regionId);}
 public boolean enter(core.game.node.entity.Entity e){return true;}
 public boolean leave(core.game.node.entity.Entity e,boolean logout){return true;}
}
