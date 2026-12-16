package core.game.global.action;
import core.game.world.update.flag.context.Animation;
// The constants the courses read, pinned text; climb(player, animation, destination, messages) is recorded.
public final class ClimbActionHandler {
    /* CLIMB_UP */
    /* CLIMB_DOWN */
    public static void climb(core.game.node.entity.player.Player player, Animation animation, core.game.world.map.Location destination, String... messages) {
        oracle.W.emit("climb", oracle.W.anim(animation), oracle.W.loc(destination), oracle.W.list((Object[]) messages));
    }
}
