// The content kit's SavedData (copied: keep the two alike) plus its ActivityData (an unrecorded getter, as in the
// original), for the Mage Training Arena dialogues (docs/mta-dialogues.md).
// Stand-in: the player's SavedData, holding its GlobalData (an unrecorded getter, as in the original).
package core.game.node.entity.player.link;
public class SavedData {
 private final GlobalData global;private final ActivityData activity;
 public SavedData(int oid){global=new GlobalData(oid);activity=new ActivityData(oid);}
 public ActivityData getActivityData(){return activity;}
 public GlobalData getGlobalData(){return global;}
}
