package core.game.node.entity.player.link.music;

import oracle.W;

/** Adapter: MusicPlayer.play, recorded. Not a port. */
public class MusicPlayer {
    public void play(MusicEntry entry) { W.emit("music", entry.getId()); }
}
