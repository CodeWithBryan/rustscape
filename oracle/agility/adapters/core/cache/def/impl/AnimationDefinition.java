package core.cache.def.impl;
// Animation.getDuration's definition read; never driven (ContentAPI animationDuration is an adapter).
public class AnimationDefinition {
    public static AnimationDefinition forId(int id) { throw new IllegalStateException("not driven"); }
    public int getDurationTicks() { throw new IllegalStateException("not driven"); }
}
