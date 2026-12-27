// Compile-only stand-in for ActivityPlugin (GDiplomacyCutscene's base, through CutscenePlugin): the members the
// cutscene's own bodies name. No activity is registered or started here (GoblinGeneralDialogue registers alone).
package core.game.activity;
import core.game.node.entity.player.Player;import core.game.world.map.Location;
public abstract class ActivityPlugin implements core.plugin.Plugin<Player> {
 protected core.game.world.map.build.DynamicRegion region;protected Location base;protected Player player;
 public ActivityPlugin(String name){throw new IllegalStateException("ActivityPlugin is not compiled here");}
 protected void setRegionBase(){throw new IllegalStateException("ActivityPlugin.setRegionBase");}
 public void registerRegion(int id){throw new IllegalStateException("ActivityPlugin.registerRegion");}
 public boolean start(Player player,boolean login,Object... args){throw new IllegalStateException("ActivityPlugin.start");}
 public void register(){throw new IllegalStateException("ActivityPlugin.register");}
 public void configure(){throw new IllegalStateException("ActivityPlugin.configure");}
 public Object fireEvent(String identifier,Object... args){throw new IllegalStateException("ActivityPlugin.fireEvent");}
 public abstract ActivityPlugin newInstance(Player p) throws Throwable;
 public abstract Location getSpawnLocation();
 public Location getBase(){throw new IllegalStateException("ActivityPlugin.getBase");}
}
