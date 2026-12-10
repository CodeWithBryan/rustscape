package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
/** Adapter: finishTask recorded with the type, level and index. */
public class AchievementDiaryManager {
    public void finishTask(Player player, DiaryType type, int level, int index) {
        oracle.W.emit("finishTask", type.name(), level, index);
    }
}
