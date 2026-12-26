// Compile-only stand-in for CutscenePlugin (GDiplomacyCutscene's base): the members the cutscene and its
// GoblinGeneralDialogue name. Never run here: the cutscene branches of the dialogue are not in the corpus.
package core.game.activity;
import core.game.node.entity.npc.NPC;import core.game.world.map.Location;
public abstract class CutscenePlugin extends ActivityPlugin {
 protected final java.util.List<NPC> npcs=new java.util.ArrayList<>();
 public CutscenePlugin(String name){super(name);}
 public void open(){throw new IllegalStateException("CutscenePlugin.open");}
 public Location getStartLocation(){throw new IllegalStateException("CutscenePlugin.getStartLocation");}
 public final void unpause(){throw new IllegalStateException("CutscenePlugin.unpause");}
 public java.util.List<NPC> getNPCS(){throw new IllegalStateException("CutscenePlugin.getNPCS");}
}
