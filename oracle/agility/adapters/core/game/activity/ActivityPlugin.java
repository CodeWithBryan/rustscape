package core.game.activity;
// The activity ActivityManager.getActivity answers: leave is recorded.
public class ActivityPlugin {
    private final String name;
    public ActivityPlugin(String name) { this.name = name; }
    public boolean leave(core.game.node.entity.Entity e, boolean logout) {
        oracle.W.emit("activity_leave", name, oracle.W.label(e), logout);
        return true;
    }
}
