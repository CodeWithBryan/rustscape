package core.net.packet.context;
import core.game.node.entity.player.Player;
/** Compile-only adapter for SummoningTrainingRoom's FluffyCutscene and FluffyDialogue, which no case runs: every member throws. */
public final class CameraContext {
    public enum CameraType { POSITION, ROTATION, SET, RESET, SHAKE }
    public CameraContext(Player player, CameraType type, int x, int y, int height, int speed, int zoomSpeed) { throw new UnsupportedOperationException("not modelled"); }
}
