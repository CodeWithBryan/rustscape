package core.game.interaction;

/** Adapter: UseWithHandler's constructor (the used items, recorded "useItems") and addHandler (recorded "useHandler"). Not a port. */
public abstract class UseWithHandler implements core.plugin.Plugin<Object> {
    public static final int OBJECT_TYPE = 2;
    public UseWithHandler(int... allowed) { oracle.W.emit("useItems", oracle.W.ints(allowed)); }
    public static void addHandler(int id, int type, UseWithHandler handler) { oracle.W.emit("useHandler", id, type); }
    public abstract boolean handle(NodeUsageEvent event);
    public Object fireEvent(String identifier, Object... args) { return null; }
}
