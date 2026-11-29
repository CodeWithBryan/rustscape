// Recording stand-in for AchievementDiaryManager.finishTask(player, type, level, index).
package core.game.node.entity.player.link.diary;
import oracle.Rec;import core.game.node.entity.player.Player;
public class AchievementDiaryManager {
 final int oid;public AchievementDiaryManager(int oid){this.oid=oid;}
 public void finishTask(Player player,DiaryType type,int level,int index){Rec.emit("finishTask",oid,player==null?null:player.oid,type==null?null:type.name(),level,index);}
}
