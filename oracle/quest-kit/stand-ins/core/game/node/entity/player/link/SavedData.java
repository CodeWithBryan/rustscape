// The quest kit's SavedData: the content kit's (its GlobalData, an unrecorded getter as in the original) plus the
// QuestData, likewise an unrecorded getter (the content kit's QuestData stand-in records its members).
package core.game.node.entity.player.link;
public class SavedData {
 private final GlobalData global;private final QuestData quest;
 public SavedData(int oid){global=new GlobalData(oid);quest=new QuestData(oid);}
 public GlobalData getGlobalData(){return global;}
 public QuestData getQuestData(){return quest;}
}
