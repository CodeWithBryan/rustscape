// The content kit's AchievementDiary (copied: keep the two alike) plus the five statics Redbeard Frank calls.
// Recording stand-in for an AchievementDiary of one type: isComplete(level, index), recorded as "diaryComplete" and
// answered from the case world's "diaryComplete" (absent: false), and updateTask(player, level, index, complete),
// recorded as "diaryUpdateTask".
package core.game.node.entity.player.link.diary;
import oracle.Rec;import core.game.node.entity.player.Player;
public class AchievementDiary {
 /** The statics Frank calls, recorded with the type and level and answered from the case's flags. */
 public static boolean canReplaceReward(Player player,DiaryType type,int level){Rec.emit("diaryCanReplace",player.oid,type.name(),level);return oracle.Oracle.worldFlag("diaryCanReplace");}
 public static boolean hasClaimedLevelRewards(Player player,DiaryType type,int level){Rec.emit("diaryHasClaimed",player.oid,type.name(),level);return oracle.Oracle.worldFlag("diaryHasClaimed");}
 public static boolean hasCompletedLevel(Player player,DiaryType type,int level){Rec.emit("diaryHasCompleted",player.oid,type.name(),level);return oracle.Oracle.worldFlag("diaryHasCompleted");}
 public static boolean flagRewarded(Player player,DiaryType type,int level){Rec.emit("diaryFlagRewarded",player.oid,type.name(),level);return oracle.Oracle.worldFlag("diaryFlag");}
 public static boolean grantReplacement(Player player,DiaryType type,int level){Rec.emit("diaryGrantReplacement",player.oid,type.name(),level);return oracle.Oracle.worldFlag("diaryGrant");}
 final DiaryType type;AchievementDiary(DiaryType type){this.type=type;}
 public boolean isComplete(int level,int index){Rec.emit("diaryComplete",type.name(),level,index);return oracle.Oracle.worldFlag("diaryComplete");}
 public void updateTask(Player player,int level,int index,boolean complete){Rec.emit("diaryUpdateTask",type.name(),player==null?null:player.oid,level,index,complete);}
}
