package core.api;
import core.game.node.entity.player.Player;
/** Adapter: the ContentAPI setVarp the training room's handle calls (no case reaches it), as static members. */
public final class ContentAPIKt {
    public static void setVarp(Player player, int varp, int value) { oracle.W.emit("setVarp", varp, value, false); }
    public static void setVarp(Player player, int varp, int value, boolean save) { oracle.W.emit("setVarp", varp, value, save); }
}
