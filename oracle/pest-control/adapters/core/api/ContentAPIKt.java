package core.api;

import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the ContentAPI members the package calls (Kotlin's file class). */
public final class ContentAPIKt {
    public static void setVarp(Player p, int index, int value) { W.emit("varp", p, index, value); }
    public static void playJingle(Player p, int id) { W.emit("jingle", p, id); }
    public static boolean isPoisoned(Entity e) { return e instanceof Player && ((Player) e).poisoned; }
    public static void curePoison(Entity e) { W.emit("curePoison", e); }
    public static void applyPoison(Entity e, Entity source, int severity) { W.emit("poison", e, source, severity); }
}
