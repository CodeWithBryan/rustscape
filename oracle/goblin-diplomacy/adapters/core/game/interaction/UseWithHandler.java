package core.game.interaction;
/** Adapter: the constructor's allowed ids, ITEM_TYPE and addHandler (recorded). */
public abstract class UseWithHandler implements core.plugin.Plugin<Object> {
    public static final int ITEM_TYPE = 0;
    protected int[] allowedNodes;
    public UseWithHandler(int... allowed) { this.allowedNodes = allowed; }
    public static void addHandler(int id, int type, UseWithHandler handler) { oracle.W.emit("addUseWith", id, type, handler.getClass().getName()); }
    public abstract boolean handle(NodeUsageEvent event);
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
