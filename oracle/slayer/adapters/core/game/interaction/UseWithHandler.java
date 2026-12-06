package core.game.interaction;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: the pinned type constants; addHandler is recorded. */
public abstract class UseWithHandler implements Plugin<Object> {
    public static final int ITEM_TYPE = 0, NPC_TYPE = 1, OBJECT_TYPE = 2, PLAYER_TYPE = 3;
    private final int[] allowedNodes;
    public UseWithHandler(int... allowedNodes) { this.allowedNodes = allowedNodes; }
    public static void addHandler(int id, int type, UseWithHandler handler) { W.emit("addHandler", id, type, handler.allowedNodes[0]); }
    public abstract boolean handle(NodeUsageEvent event);
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
