package core.game.interaction;
import oracle.W;
/** Adapter: the type constants, the allowed nodes and addHandler, which records the key. */
public abstract class UseWithHandler implements core.plugin.Plugin<Object> {
    public static final int ITEM_TYPE = 0;
    public static final int NPC_TYPE = 1;
    public static final int OBJECT_TYPE = 2;
    public static final int PLAYER_TYPE = 3;
    public int[] allowedNodes;
    public UseWithHandler(int... allowedNodes) { this.allowedNodes = allowedNodes; }
    public static void addHandler(int id, int type, UseWithHandler handler) {
        W.register("use", type, id, handler.getClass().getName());
    }
    public abstract boolean handle(NodeUsageEvent event);
}
