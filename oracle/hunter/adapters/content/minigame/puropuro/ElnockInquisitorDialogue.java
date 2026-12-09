package content.minigame.puropuro;
import oracle.W;
/** Adapter: the dialogue PuroPuroPlugin defines (not compiled here); its openShop, which PuroOptionHandler's "trade" calls, is recorded. */
public final class ElnockInquisitorDialogue implements core.plugin.Plugin<Object> {
    public ElnockInquisitorDialogue() {}
    @Override public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    public static void openShop(core.game.node.entity.player.Player player) { W.emit("openShop"); }
}
