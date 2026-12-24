// The quest kit's SavedData: the content kit's (its GlobalData, an unrecorded getter as in the original) plus the
// saved quest data (QuestData, the content kit's stand-in, which records its Dragon Slayer and Priest in Peril
// members), likewise an unrecorded getter.
package core.game.node.entity.player.link;
public class SavedData {
 private final GlobalData global;private final QuestData quest;
 public SavedData(int oid){global=new GlobalData(oid);quest=new QuestData(oid);}
 public GlobalData getGlobalData(){return global;}
 public QuestData getQuestData(){return quest;}
}
