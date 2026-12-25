package core.api;
import core.game.node.entity.player.Player;
/** Adapter: the ContentAPI setVarp DragonSlayerCutscene.end calls, recorded, as static members. */
public final class ContentAPIKt {
    public static void setVarp(Player player, int varp, int value) { oracle.W.emit("setVarp", varp, value, false); }
    public static void setVarp(Player player, int varp, int value, boolean save) { oracle.W.emit("setVarp", varp, value, save); }
}
