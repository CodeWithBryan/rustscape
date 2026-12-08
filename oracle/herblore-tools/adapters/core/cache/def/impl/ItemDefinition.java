package core.cache.def.impl;
import core.game.interaction.OptionHandler;
import oracle.W;
/** Adapter: the static option handler map, recorded; the answer is whether a handler was replaced. */
public final class ItemDefinition {
    public static boolean setOptionHandler(String name, OptionHandler handler) {
        OptionHandler old = W.optionHandlers.put(name, handler);
        W.emit("setOptionHandler", name, handler.getClass().getSimpleName());
        return old != null;
    }
}
