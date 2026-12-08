package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: a recorded finishTask. */
public final class AchievementDiaryManager {
    public void finishTask(Player player, DiaryType type, int level, int index) {
        W.emit("finishTask", player == W.player, type.name(), level, index);
    }
}
