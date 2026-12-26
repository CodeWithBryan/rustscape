package core.game.node.entity.player.link.music;

/** Adapter: a music entry by id. Not a port. */
public class MusicEntry {
    private final int id;
    private MusicEntry(int id) { this.id = id; }
    public static MusicEntry forId(int id) { return new MusicEntry(id); }
    public int getId() { return id; }
}
