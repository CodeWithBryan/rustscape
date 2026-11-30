// Stand-in: the player's SavedData, holding its GlobalData (an unrecorded getter, as in the original).
package core.game.node.entity.player.link;
public class SavedData {
 private final GlobalData global;
 public SavedData(int oid){global=new GlobalData(oid);}
 public GlobalData getGlobalData(){return global;}
}
