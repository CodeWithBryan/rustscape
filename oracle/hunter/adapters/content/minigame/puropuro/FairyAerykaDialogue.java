package content.minigame.puropuro;
/** Adapter: the dialogue PuroPuroPlugin defines (its own corpus is oracle/fairy-aeryka-dialogue); definePlugin is recorded. */
public final class FairyAerykaDialogue implements core.plugin.Plugin<Object> {
    public FairyAerykaDialogue() {}
    @Override public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
