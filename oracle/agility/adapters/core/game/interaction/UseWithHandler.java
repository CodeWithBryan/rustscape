package core.game.interaction;
// The handler base: its type constants (pinned) and addHandler, recorded with the handler kept for the driver.
public abstract class UseWithHandler implements core.plugin.Plugin<Object> {
    /* USE_WITH_TYPES */
    public UseWithHandler(int... allowedNodes) { }
    public static void addHandler(int id, int type, UseWithHandler handler) {
        oracle.W.emit("use_with_handler", id, type, handler.getClass().getName());
        oracle.W.handlers.put(id + ":use:" + type, handler);
    }
    public abstract boolean handle(NodeUsageEvent event);
    public Object fireEvent(String identifier, Object... args) { return null; }
}
