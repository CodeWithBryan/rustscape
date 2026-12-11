package core.game.interaction;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: addHandler recorded with the handler's item ids, the handler kept. */
public abstract class UseWithHandler implements Plugin<Object> {
    public static final int OBJECT_TYPE = 1;
    private final int[] allowed;
    public UseWithHandler(int... allowed) { this.allowed = allowed; }
    public static void addHandler(int id, int type, UseWithHandler handler) {
        W.emit("useWith", id, W.ints(handler.allowed));
        oracle.Oracle.useWith = handler;
    }
    public abstract boolean handle(NodeUsageEvent event);
    public Object fireEvent(String identifier, Object... args) { return null; }
}
