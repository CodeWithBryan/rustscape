package core.game.global.action;

/** Adapter: DoorActionHandler.handleDoor(player, scenery), recorded "cs.openDoor" with the cutscene object's region coordinates. Not a port. */
public final class DoorActionHandler {
    public static boolean handleDoor(core.game.node.entity.player.Player p, core.game.node.scenery.Scenery s) {
        oracle.W.emit("cs.openDoor", s.getLocation().getX(), s.getLocation().getY()); return true;
    }
}
