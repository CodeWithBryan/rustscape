// Recording stand-in for ZoneBuilder.configure(zone) (ErnestTheChickenPlugin's LeverZone): recorded as
// "zoneConfigure" with the zone's name, then the zone's configure() (as the original's), the zone kept for the case's
// zone action (oracle/content-kit/ops/zone.java: the last zone configured in the case world). Not a port of
// ZoneBuilder.
package core.game.world.map.zone;
import oracle.Rec;
public final class ZoneBuilder {
 private static Object world;private static MapZone last;
 public static void configure(MapZone zone){Rec.emit("zoneConfigure",zone.getName());world=oracle.Oracle.npcs;last=zone;zone.configure();}
 /** The zone the case world configured last (an unrecorded harness lookup), else null. */
 public static MapZone kitZone(){return world==oracle.Oracle.npcs?last:null;}
}
