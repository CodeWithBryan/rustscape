package core.game.global;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the declared master flag; the purchase is recorded and answered by the declared "purchase". */
public final class Skillcape {
    public static boolean isMaster(Player player, int skill) { W.emit("isMaster", skill); return W.flag("master"); }
    public static boolean purchase(Player player, int skill) { W.emit("purchase", skill); return W.flag("purchase"); }
}
