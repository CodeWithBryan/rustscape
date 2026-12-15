package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the diaries, finishTask recorded, getKaramjaGlove from the case's "glove" (-1 without one). */
public final class AchievementDiaryManager {
    public AchievementDiary getDiary(DiaryType type) { return new AchievementDiary(type); }
    public void finishTask(Player player, DiaryType type, int level, int index) {
        W.emit("diaryFinish", type.name(), level, index);
    }
    public int getKaramjaGlove() {
        W.emit("karamjaGlove");
        Object g = W.state.get("glove");
        return g == null ? -1 : ((Number) g).intValue();
    }
}
