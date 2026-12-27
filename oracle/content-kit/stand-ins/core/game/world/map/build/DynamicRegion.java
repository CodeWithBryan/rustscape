// Compile-only stand-in for DynamicRegion (GDiplomacyCutscene.configure).
package core.game.world.map.build;
public class DynamicRegion {
 public static DynamicRegion create(int id){throw new IllegalStateException("DynamicRegion.create");}
 public int getId(){throw new IllegalStateException("DynamicRegion.getId");}
}
