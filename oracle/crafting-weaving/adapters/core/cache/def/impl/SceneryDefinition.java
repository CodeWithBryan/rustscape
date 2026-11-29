package core.cache.def.impl;
/** Adapter: `setOptionHandler(name, handler)` is recorded and answers true. */
public final class SceneryDefinition {
    public static boolean setOptionHandler(String name, core.game.interaction.OptionHandler handler) {
        oracle.W.option(name, handler);
        return true;
    }
}
