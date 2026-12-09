package content.minigame.puropuro;
/** Adapter: the dialogue PuroPuroPlugin defines (its own corpus is oracle/wandering-impling-dialogue); definePlugin is recorded. */
public final class WanderingImplingDialogue implements core.plugin.Plugin<Object> {
    public WanderingImplingDialogue() {}
    @Override public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
