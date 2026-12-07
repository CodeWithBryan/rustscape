package core.game.activity;
// start and getActivity are recorded; start answers true.
public final class ActivityManager {
    public static boolean start(core.game.node.entity.player.Player player, String name, boolean login, Object... args) {
        oracle.W.emit("activity_start", name, oracle.W.label(player), login);
        return true;
    }
    public static ActivityPlugin getActivity(String name) {
        oracle.W.emit("activity_get", name);
        return new ActivityPlugin(name);
    }
}
