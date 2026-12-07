package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
// finishTask, getDiary(type).isComplete and updateTask are recorded; isComplete is the case's "diary".
public class AchievementDiaryManager {
    public void finishTask(Player player, DiaryType type, int level, int index) {
        oracle.W.emit("diary_finish", type.ordinal(), level, index);
    }
    // getKaramjaGlove: recorded, the case's "glove" (else -1).
    public int getKaramjaGlove() {
        oracle.W.emit("karamja_glove");
        return oracle.W.state.containsKey("glove") ? oracle.W.number("glove") : -1;
    }
    public AchievementDiary getDiary(DiaryType type) { return new AchievementDiary(type); }
}
