package core.cache.def.impl;
import oracle.W;
/** Adapter: an animation's duration in ticks is the case's (from the cache in the live world). */
public class AnimationDefinition {
    private final int id;
    private AnimationDefinition(int id) { this.id = id; }
    public static AnimationDefinition forId(int id) { return new AnimationDefinition(id); }
    public int getDurationTicks() { W.emit("duration", id); return W.duration(id); }
    public int getDuration() { return getDurationTicks() * 600; }
}
