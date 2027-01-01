package core.api;
import core.game.node.entity.player.Player;
/** Adapter: ContentAPI's setVarp is recorded. */
public final class ContentAPIKt {
    public static void setVarp(Player player, int varp, int value, boolean save) {
        oracle.W.emit("setVarp", oracle.W.label(player), varp, value, save);
    }
}
