package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: records finishTask. */
public final class AchievementDiaryManager {
    public void finishTask(Player player, DiaryType type, int level, int index) { W.emit("finishTask", type.name(), level, index); }
}
