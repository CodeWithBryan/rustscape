package content.region.misthalin.varrock.quest.dragonslayer;
import core.plugin.Plugin;
/** Stand-in: a plugin DragonSlayer.newInstance names (its own corpus covers it; here only its class is recorded). */
public final class DragonSlayerCutscene implements Plugin<Object> {
    @Override public Plugin<Object> newInstance(Object arg) { return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
