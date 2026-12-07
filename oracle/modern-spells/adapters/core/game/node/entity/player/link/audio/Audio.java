package core.game.node.entity.player.link.audio;
/** Adapter: an audio's fields (the constructors the sources call). */
public final class Audio {
    public final int id, delay, loops;
    public Audio(int id) { this(id, 0, 1); }
    public Audio(int id, int delay, int loops) { this.id = id; this.delay = delay; this.loops = loops; }
    public int getId() { return id; }
}
