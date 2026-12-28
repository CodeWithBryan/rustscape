// The Dig Site's overlay (copied from the estate agent's) of the kit AchievementDiaryManager: hasCompletedTask(type, level, index) with the
// original body (getDiary(type).isComplete(level, index), recorded by the AchievementDiary stand-in).
// Recording stand-in for AchievementDiaryManager: finishTask(player, type, level, index) (the Lumbridge Guide) and
// getDiary(type), an unrecorded getter answering the AchievementDiary stand-in of that type (ManDialoguePlugin).
package core.game.node.entity.player.link.diary;
import oracle.Rec;import core.game.node.entity.player.Player;
public class AchievementDiaryManager {
 final int oid;public AchievementDiaryManager(int oid){this.oid=oid;}
 public void finishTask(Player player,DiaryType type,int level,int index){Rec.emit("finishTask",oid,player==null?null:player.oid,type==null?null:type.name(),level,index);}
 public AchievementDiary getDiary(DiaryType type){return new AchievementDiary(type);}
 /* ORIGINAL_METHOD core/game/node/entity/player/link/diary/AchievementDiaryManager.java :: public boolean hasCompletedTask(DiaryType type, int level, int index) */
}
