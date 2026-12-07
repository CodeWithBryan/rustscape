package core.game.interaction;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: the allowed nodes and a recording addHandler. */
public abstract class UseWithHandler implements Plugin<Object> {
    public static final int ITEM_TYPE = 0, NPC_TYPE = 1, OBJECT_TYPE = 2, PLAYER_TYPE = 3;
    public static UseWithHandler last;
    private final int[] allowedNodes;
    public UseWithHandler(int... allowedNodes) { this.allowedNodes = allowedNodes; }
    public int[] getAllowedNodes() { return allowedNodes; }
    public static void addHandler(int id, int type, UseWithHandler handler) {
        W.emit("addHandler", id, type);
        last = handler;
    }
    public abstract boolean handle(NodeUsageEvent event);
}
