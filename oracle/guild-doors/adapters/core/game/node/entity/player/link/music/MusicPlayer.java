package core.game.node.entity.player.link.music;
import oracle.W;
/** Adapter: an unlock, recorded. */
public final class MusicPlayer {
    public void unlock(int id) { W.emit("musicUnlock", id); }
}
