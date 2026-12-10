package core.game.global.action;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: keeps the registered actions in order. */
public final class DigSpadeHandler {
    public static boolean register(Location location, DigAction action) {
        W.dig(location, action);
        return true;
    }
}
