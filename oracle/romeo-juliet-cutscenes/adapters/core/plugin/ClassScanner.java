package core.plugin;
/** Adapter: definePlugin is recorded; a dialogue plugin (DialoguePlugin's DIALOGUE manifest) is init()ed, as the
 * original's body does. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        oracle.W.emit("definePlugin", plugin.getClass().getName());
        if (plugin instanceof core.game.dialogue.DialoguePlugin) ((core.game.dialogue.DialoguePlugin) plugin).init();
    }
}
