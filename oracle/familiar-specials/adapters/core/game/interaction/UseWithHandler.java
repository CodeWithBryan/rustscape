package core.game.interaction;
import core.plugin.Plugin;
import oracle.W;
// UseWithHandler(ids...) and addHandler(id, type, handler): recorded.
public abstract class UseWithHandler implements Plugin<Object> {
    public static final int ITEM_TYPE = 0, NPC_TYPE = 1, OBJECT_TYPE = 2, PLAYER_TYPE = 3;
    private final int[] allowed;
    public UseWithHandler(int... allowed) { this.allowed = allowed; }
    public int[] getIds() { return allowed; }
    // The last handler added: the driver's "usewith" runs it.
    public static UseWithHandler last;
    public static void addHandler(int id, int type, UseWithHandler handler) { W.emit("add_use_handler", id, type); last = handler; }
    public abstract boolean handle(NodeUsageEvent event);
    public Object fireEvent(String identifier, Object... args) { return null; }
}
