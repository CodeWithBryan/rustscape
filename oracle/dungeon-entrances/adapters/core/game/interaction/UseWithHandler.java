package core.game.interaction;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: the handler's shape; addHandler records the key and keeps the handler for the case. */
public abstract class UseWithHandler implements Plugin<Object> {
    public static final int ITEM_TYPE = 0;
    public static final int NPC_TYPE = 1;
    public static final int OBJECT_TYPE = 2;
    public static final int PLAYER_TYPE = 3;
    public final int[] allowed;
    public UseWithHandler(int... allowedNodes) { this.allowed = allowedNodes; }
    public static void addHandler(int id, int type, UseWithHandler handler) { W.useWith(id, type, handler); }
    public abstract boolean handle(NodeUsageEvent event);
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
