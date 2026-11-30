// Recording stand-in for an AchievementDiary of one type: isComplete(level, index), recorded as "diaryComplete" and
// answered from the case world's "diaryComplete" (absent: false), and updateTask(player, level, index, complete),
// recorded as "diaryUpdateTask".
package core.game.node.entity.player.link.diary;
import oracle.Rec;import core.game.node.entity.player.Player;
public class AchievementDiary {
 final DiaryType type;AchievementDiary(DiaryType type){this.type=type;}
 public boolean isComplete(int level,int index){Rec.emit("diaryComplete",type.name(),level,index);return oracle.Oracle.worldFlag("diaryComplete");}
 public void updateTask(Player player,int level,int index,boolean complete){Rec.emit("diaryUpdateTask",type.name(),player==null?null:player.oid,level,index,complete);}
}
