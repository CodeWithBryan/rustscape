package core.plugin;
import oracle.W;
// ClassScanner.definePlugin(plugin): recorded, then the plugin's newInstance(null) (no manifest: an ACTION plugin);
// an option handler it defines is kept for the driver's "option" operation.
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("define_plugin", plugin.getClass().getName());
        if (plugin instanceof core.game.interaction.OptionHandler) core.game.interaction.OptionHandler.last = (core.game.interaction.OptionHandler) plugin;
        try {
            plugin.newInstance(null);
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }
}
