package core.plugin;

/** Adapter: definePlugin's branches the arena's plugins take: a DialoguePlugin's init (its manifest's DIALOGUE type), else newInstance(null). */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        try {
            if (plugin instanceof core.game.dialogue.DialoguePlugin) ((core.game.dialogue.DialoguePlugin) plugin).init();
            else plugin.newInstance(null);
        } catch (Throwable e) {
            throw new RuntimeException(e);
        }
    }
}
