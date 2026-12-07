package core.cache.def.impl;
import core.game.interaction.OptionHandler;
/** Adapter: a recorded setOptionHandler. */
public final class SceneryDefinition {
    public static boolean setOptionHandler(String name, OptionHandler handler) {
        oracle.W.option(name, handler);
        return true;
    }
}
