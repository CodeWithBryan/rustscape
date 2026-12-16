package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
// The members the shortcuts call, recorded.
public class AchievementDiary {
    private final DiaryType type;
    AchievementDiary(DiaryType type) { this.type = type; }
    public boolean isComplete(int level, int index) {
        oracle.W.emit("diary_complete", type.ordinal(), level, index);
        return Boolean.TRUE.equals(oracle.W.state.get("diary"));
    }
    // isComplete(): recorded, the case's "diary_all".
    public boolean isComplete() {
        oracle.W.emit("diary_all", type.ordinal());
        return Boolean.TRUE.equals(oracle.W.state.get("diary_all"));
    }
    public void updateTask(Player player, int level, int index, boolean complete) {
        oracle.W.emit("diary_update", type.ordinal(), level, index, complete);
    }
}
