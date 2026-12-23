package core.plugin;
/** Adapter: definePlugin as ClassScanner's: a DIALOGUE plugin (DialoguePlugin's manifest) is init()ed, others newInstance(null). */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        try {
            if (plugin instanceof core.game.dialogue.DialoguePlugin) {
                oracle.W.emit("definePlugin", plugin.getClass().getName());
                ((core.game.dialogue.DialoguePlugin) plugin).init();
            } else {
                plugin.newInstance(null);
            }
        } catch (Throwable t) {
            throw new RuntimeException(t);
        }
    }
}
