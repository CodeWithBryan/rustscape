package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
// finishTask, getDiary(type).isComplete and updateTask are recorded; isComplete is the case's "diary".
public class AchievementDiaryManager {
    public void finishTask(Player player, DiaryType type, int level, int index) {
        oracle.W.emit("diary_finish", type.ordinal(), level, index);
    }
    public AchievementDiary getDiary(DiaryType type) { return new AchievementDiary(type); }
}
