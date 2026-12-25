package content.region.misthalin.lumbridge.dialogue;
import core.plugin.Plugin;
/** Stand-in: the Duke's dialogue DragonSlayer.newInstance names (docs/rune-mysteries.md's corpus). */
public final class DukeHoracioDialogue implements Plugin<Object> {
    @Override public Plugin<Object> newInstance(Object arg) { return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
