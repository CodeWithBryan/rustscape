package core.cache.def.impl;
// Animation.getDuration's definition read: forId recorded, the duration the case's "durations" (else 1).
public class AnimationDefinition {
    private final int id;
    private AnimationDefinition(int id) { this.id = id; }
    public static AnimationDefinition forId(int id) {
        oracle.W.emit("animation_definition", id);
        return new AnimationDefinition(id);
    }
    public int getDurationTicks() { return oracle.W.duration(id); }
}
