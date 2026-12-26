package core.game.node.entity.player.link.diary;

import oracle.W;

/** Adapter: hasCompletedTask, from the case ("varrockTask": Varrock's level 1 task 1). Not a port. */
public class AchievementDiaryManager {
    public boolean hasCompletedTask(DiaryType type, int level, int task) {
        W.emit("diaryTask", type.name(), level, task);
        return type == DiaryType.VARROCK && level == 1 && task == 1 && W.flag("varrockTask");
    }
}
