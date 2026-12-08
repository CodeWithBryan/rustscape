package core.api;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;
// The ContentAPI functions the classes import statically.
public final class ContentAPIKt {
    public static void playAudio(Player player, int sound) { W.emit("play_audio", player.key, sound); }
    public static void applyPoison(Entity entity, Entity source, int severity) { W.emit("apply_poison", entity.key, source.key, severity); }
    public static void curePoison(Entity entity) { W.emit("cure_poison", entity.key); }
    public static void removeTimer(Entity entity, String identifier) { W.emit("remove_timer", entity.key, identifier); }
    public static boolean isPoisoned(Entity entity) { throw new UnsupportedOperationException(); }
    public static void stun(Entity entity, int ticks) { W.emit("stun", entity.key, ticks); }
}
