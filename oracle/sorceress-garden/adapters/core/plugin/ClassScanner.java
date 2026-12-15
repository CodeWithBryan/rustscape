package core.plugin;
import core.game.dialogue.DialoguePlugin;
import oracle.W;
/**
 * Adapter: ClassScanner.definePlugin's branches this content reaches: a DialoguePlugin (its DIALOGUE manifest) is
 * init()ed, any other plugin newInstance(null)d; a failure is printed and swallowed, as the original's catch.
 */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("definePlugin", plugin.getClass().getSimpleName());
        try {
            if (plugin instanceof DialoguePlugin) ((DialoguePlugin) plugin).init();
            else plugin.newInstance(null);
        } catch (Throwable e) {
            W.emit("definePluginFailed", e.getClass().getSimpleName());
        }
    }
}
