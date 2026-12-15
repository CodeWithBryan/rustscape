package core.game.node.entity.player.link.diary;
import core.game.node.entity.player.Player;
import oracle.W;
/**
 * Adapter: one diary of the case: a level is complete when "levels" lists "TYPE:level", a task when "tasks" lists
 * "TYPE:level:index"; updateTask is recorded and marks the task.
 */
public final class AchievementDiary {
    private final DiaryType type;
    public AchievementDiary(DiaryType type) { this.type = type; }
    public boolean isComplete(int level) {
        W.emit("diaryLevelComplete", type.name(), level);
        return W.has("levels", type.name() + ":" + level);
    }
    public boolean isComplete(int level, int index) {
        W.emit("diaryTaskComplete", type.name(), level, index);
        return W.has("tasks", type.name() + ":" + level + ":" + index);
    }
    public void updateTask(Player player, int level, int index, boolean complete) {
        W.emit("diaryUpdate", type.name(), level, index, complete);
        W.setEntry("tasks", type.name() + ":" + level + ":" + index, complete);
    }
}
