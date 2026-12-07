package content.global.skill.hunter;
/** Adapter: stands in for the unported falconry activity; HunterPlugin only defines it. */
public final class FalconryActivityPlugin implements core.plugin.Plugin<Object> {
    @Override public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
}
