package core.game.node.entity.player.link.diary;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the declared answers of the diary's reward checks; the reward calls are recorded. */
public final class AchievementDiary {
    public static boolean canClaimLevelRewards(Player player, DiaryType type, int level) {
        W.emit("canClaimLevelRewards", type.name(), level);
        return W.flag("canClaim");
    }
    public static boolean canReplaceReward(Player player, DiaryType type, int level) {
        W.emit("canReplaceReward", type.name(), level);
        return W.flag("canReplace");
    }
    public static boolean flagRewarded(Player player, DiaryType type, int level) {
        W.emit("flagRewarded", type.name(), level);
        return true;
    }
    public static boolean grantReplacement(Player player, DiaryType type, int level) {
        W.emit("grantReplacement", type.name(), level);
        return true;
    }
}
