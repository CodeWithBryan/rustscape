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
    public static boolean addItem(Player player, int id, int amount, Container container) {
        W.emit("bank_add", player.key, id, amount);
        return !W.flag("bankAddFails");
    }
    // removeItem(player, item, container): false for the containers the case lists in "apiRemoveFails".
    public static <T> boolean removeItem(Player player, T item, Container container) {
        core.game.node.item.Item it = (core.game.node.item.Item) item;
        W.emit("container_remove", player.key, container.name(), it.getId(), it.getAmount());
        Object v = W.state.get("apiRemoveFails");
        return v == null || !((org.json.simple.JSONArray) v).contains(container.name());
    }
    public static void stun(Entity entity, int ticks) { W.emit("stun", entity.key, ticks); }
}
